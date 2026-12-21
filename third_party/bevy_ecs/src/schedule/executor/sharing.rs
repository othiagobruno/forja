//! (Forja) Runs a schedule in the thread that asked for it, and calls other threads only when they help.

use alloc::{boxed::Box, vec::Vec};
use bevy_platform::{cell::SyncUnsafeCell, time::Instant};
use bevy_tasks::{
    futures_lite::future::yield_now, ComputeTaskPool, Scope, TaskPool, ThreadExecutor,
};
use core::{
    any::Any,
    cell::Cell,
    sync::atomic::{AtomicU32, Ordering::Relaxed},
};
use fixedbitset::FixedBitSet;
use std::{
    sync::{Mutex, MutexGuard},
    thread_local,
};

use super::{
    __rust_begin_short_backtrace,
    multi_threaded::{
        apply_deferred, evaluate_and_fold_conditions, handle_errors, Conditions, MainThreadExecutor,
    },
};
use crate::{
    error::ErrorHandler,
    schedule::{is_apply_deferred, SystemExecutor, SystemSchedule, SystemWithAccess},
    world::{unsafe_world_cell::UnsafeWorldCell, World},
};

/// A system that takes at least this many nanoseconds is worth calling another thread for.
const LONG: u32 = 50_000;
/// Calling a thread pays when the one that calls has at least this many nanoseconds of other work to do meanwhile.
const MEANWHILE: u32 = 20_000;
/// How long the systems take is measured on the first runs, and then on one of every so many.
const FIRST: u32 = 4;
const EVERY: u32 = 16;

/// This is the main thread.
#[cfg(all(not(target_arch = "wasm32"), feature = "multi_threaded"))]
fn is_main(main: &ThreadExecutor) -> bool {
    main.ticker().is_some()
}
/// This is the main thread: here there is no other.
#[cfg(not(all(not(target_arch = "wasm32"), feature = "multi_threaded")))]
fn is_main(_: &ThreadExecutor) -> bool {
    true
}

thread_local! {
    /// This thread has the state of a run in its hands.
    static HOLDS: Cell<bool> = const { Cell::new(false) };
    /// How many systems this thread is in the middle of, one inside the other.
    static INSIDE: Cell<u32> = const { Cell::new(0) };
}

/// Runs a schedule in the thread that asked for it, and calls other threads only when they help.
///
/// [`MultiThreadedExecutor`](super::MultiThreadedExecutor) makes a task of every system, and most systems of a game take less
/// than handing one to another thread and hearing back. Here the thread that ends a system takes the next one that is ready
/// by itself. It calls another thread only for a system that takes long ([`LONG`]), when there is something else to do
/// meanwhile. Nothing waits for who was called: who gets there first takes the system.
///
/// A system that only the main thread runs goes to it when the schedule is of another thread, after its conditions are asked
/// here: the main thread can be in the middle of something long, and most of these have nothing to do.
///
/// What may run together, and what has to come first, is the same as there.
pub struct SharingExecutor {
    plan: Plan,
    state: Mutex<State>,
    /// How long each system takes, in nanoseconds.
    took: Vec<AtomicU32>,
    runs: u32,
    /// Setting when true applies deferred system buffers after all systems have run
    apply_final_deferred: bool,
    /// When set, tells the executor that a thread has panicked.
    panic_payload: Mutex<Option<Box<dyn Any + Send>>>,
}

/// What is known about the systems before they run.
#[derive(Default)]
struct Plan {
    systems: Vec<Facts>,
    /// The systems that cannot run together with the conditions of each set.
    set_condition_conflicts: Vec<FixedBitSet>,
    /// Systems that wait for no other.
    first: FixedBitSet,
    /// Exclusive systems: nothing else runs with them, and only the thread of the schedule runs them.
    alone: FixedBitSet,
    /// Systems that only the main thread runs.
    main: FixedBitSet,
}
struct Facts {
    /// The systems that cannot run together with this one.
    conflicts: FixedBitSet,
    /// The systems that cannot run together with the conditions of this one. Apart from `conflicts`, because a system that is
    /// already known to be skipped needs only these.
    condition_conflicts: FixedBitSet,
    /// The systems that wait for this one.
    dependents: Vec<usize>,
}

/// Where a run is.
#[derive(Default)]
struct State {
    /// How many systems each one still waits for.
    waits_for: Vec<usize>,
    ready: FixedBitSet,
    running: FixedBitSet,
    how_many: usize,
    /// An exclusive system is running.
    alone: bool,
    /// The main thread is taken: a system that only it runs, or an exclusive one.
    main: bool,
    evaluated_sets: FixedBitSet,
    skipped: FixedBitSet,
    completed: FixedBitSet,
    /// Systems that ran and did not have their buffers applied.
    unapplied: FixedBitSet,
    /// The ones that take long, and may run anywhere.
    long: FixedBitSet,
    /// The thread of the schedule is at work, or was called back.
    home: bool,
    /// Threads of the pool that were called and did not leave.
    helpers: usize,
    /// Threads that were called for a long system and did not arrive.
    coming: usize,
}

/// Who is asking for a system.
#[derive(Copy, Clone, PartialEq)]
enum Me {
    /// The thread of the schedule.
    Home,
    /// The main thread, when it is another one.
    Main,
    /// A thread of the pool.
    Helper,
}

/// What the threads of a run share.
struct Environment<'env, 'sys> {
    executor: &'env SharingExecutor,
    systems: &'sys [SyncUnsafeCell<SystemWithAccess>],
    conditions: SyncUnsafeCell<Conditions<'sys>>,
    world: UnsafeWorldCell<'env>,
    error_handler: ErrorHandler,
    /// The thread of the schedule is the main one.
    home_is_main: bool,
    /// How many threads the pool has.
    pool: usize,
    /// The systems are measured in this run.
    measure: bool,
}

#[derive(Copy, Clone)]
struct Run<'scope, 'env, 'sys> {
    env: &'env Environment<'env, 'sys>,
    scope: &'scope Scope<'scope, 'env, ()>,
}

/// The state of a run, in the hands of this thread.
struct Held<'a>(MutexGuard<'a, State>);

impl Drop for Held<'_> {
    fn drop(&mut self) {
        HOLDS.set(false);
    }
}

impl Default for SharingExecutor {
    fn default() -> Self {
        Self::new()
    }
}

impl SharingExecutor {
    /// Creates a new executor for use with a [`Schedule`](crate::schedule::Schedule).
    pub fn new() -> Self {
        Self {
            plan: Plan::default(),
            state: Mutex::default(),
            took: Vec::new(),
            runs: 0,
            apply_final_deferred: true,
            panic_payload: Mutex::new(None),
        }
    }
}

impl SystemExecutor for SharingExecutor {
    fn init(&mut self, schedule: &SystemSchedule) {
        let (systems, sets) = (schedule.system_ids.len(), schedule.set_ids.len());
        let empty = || FixedBitSet::with_capacity(systems);
        let mut plan = Plan {
            systems: Vec::with_capacity(systems),
            set_condition_conflicts: Vec::with_capacity(sets),
            first: empty(),
            alone: empty(),
            main: empty(),
        };
        for (i, system) in schedule.systems.iter().enumerate() {
            plan.systems.push(Facts {
                conflicts: empty(),
                condition_conflicts: empty(),
                dependents: schedule.system_dependents[i].clone(),
            });
            let alone = system.access.is_exclusive();
            plan.first.set(i, schedule.system_dependencies[i] == 0);
            plan.alone.set(i, alone);
            plan.main.set(i, !alone && !system.system.is_send());
        }
        for (i, system) in schedule.systems.iter().enumerate() {
            for (k, other) in schedule.systems.iter().enumerate() {
                if k < i && !other.access.is_compatible(&system.access) {
                    plan.systems[i].conflicts.insert(k);
                    plan.systems[k].conflicts.insert(i);
                }
                if schedule.system_conditions[i]
                    .iter()
                    .any(|c| !other.access.is_compatible(&c.access))
                {
                    plan.systems[i].condition_conflicts.insert(k);
                }
            }
        }
        for conditions in &schedule.set_conditions {
            let mut conflicts = empty();
            for (k, other) in schedule.systems.iter().enumerate() {
                conflicts.set(
                    k,
                    conditions
                        .iter()
                        .any(|c| !other.access.is_compatible(&c.access)),
                );
            }
            plan.set_condition_conflicts.push(conflicts);
        }
        self.plan = plan;
        self.took = (0..systems).map(|_| AtomicU32::new(0)).collect();
        self.runs = 0;
        *self.state.get_mut().unwrap() = State {
            waits_for: Vec::with_capacity(systems),
            ready: empty(),
            running: empty(),
            evaluated_sets: FixedBitSet::with_capacity(sets),
            skipped: empty(),
            completed: empty(),
            unapplied: empty(),
            long: empty(),
            ..State::default()
        };
    }

    fn run(
        &mut self,
        schedule: &mut SystemSchedule,
        world: &mut World,
        _skip_systems: Option<&FixedBitSet>,
        error_handler: ErrorHandler,
    ) {
        if schedule.systems.is_empty() {
            return;
        }
        let state = self.state.get_mut().unwrap();
        state.waits_for.clone_from(&schedule.system_dependencies);
        state.ready.clone_from(&self.plan.first);
        state.home = true;

        // Who takes long, when there is news about it.
        let timed = |run: u32| run < FIRST || run.is_multiple_of(EVERY);
        if self.runs > 0 && timed(self.runs - 1) {
            for (i, took) in self.took.iter().enumerate() {
                let anywhere = !self.plan.alone.contains(i) && !self.plan.main.contains(i);
                state.long.set(i, anywhere && took.load(Relaxed) >= LONG);
            }
        }
        let measure = timed(self.runs);
        self.runs = self.runs.checked_add(1).unwrap_or(FIRST);

        // If stepping is enabled, make sure we skip those systems that should not be run.
        #[cfg(feature = "bevy_debug_stepping")]
        if let Some(skipped) = _skip_systems {
            debug_assert_eq!(skipped.len(), state.completed.len());
            state.completed |= skipped;
            // What waits for them does not wait any longer.
            for i in skipped.ones() {
                state.tell_dependents(&self.plan, i);
                state.ready.remove(i);
            }
        }

        let main = world
            .get_resource::<MainThreadExecutor>()
            .map(|e| e.0.clone());
        let main = main.as_deref();
        let pool = ComputeTaskPool::get_or_init(TaskPool::default);
        let env = &Environment {
            executor: &*self,
            systems: SyncUnsafeCell::from_mut(schedule.systems.as_mut_slice()).as_slice_of_cells(),
            conditions: SyncUnsafeCell::new(Conditions {
                system_conditions: &mut schedule.system_conditions,
                set_conditions: &mut schedule.set_conditions,
                sets_with_conditions_of_systems: &schedule.sets_with_conditions_of_systems,
                systems_in_sets_with_conditions: &schedule.systems_in_sets_with_conditions,
            }),
            world: world.as_unsafe_world_cell(),
            error_handler,
            home_is_main: main.is_none_or(is_main),
            pool: pool.thread_num(),
            measure,
        };
        // What is called from inside ends before this does.
        pool.scope_with_executor(false, main, |scope| {
            Run { env, scope }.work(Me::Home, None, false);
        });
        // End the borrows of self and world in the environment by copying out the reference to the systems.
        let systems = env.systems;

        let state = self.state.get_mut().unwrap();
        let payload = self.panic_payload.get_mut().unwrap();
        if self.apply_final_deferred {
            // Commands are applied while on the thread of the schedule.
            if let Err(err) = apply_deferred(&state.unapplied, systems, world, error_handler) {
                *payload = Some(err);
            }
            state.unapplied.clear();
        }
        debug_assert!(state.ready.is_clear() && state.running.is_clear());
        debug_assert!(state.completed.count_ones(..) == systems.len());
        state.evaluated_sets.clear();
        state.skipped.clear();
        state.completed.clear();
        if let Some(payload) = payload.take() {
            std::panic::resume_unwind(payload);
        }
    }

    fn set_apply_final_deferred(&mut self, value: bool) {
        self.apply_final_deferred = value;
    }
}

impl<'scope, 'env: 'scope, 'sys> Run<'scope, 'env, 'sys> {
    /// Runs systems until there is nothing for this thread, from the one that was given to it, if any. `arrives`: it was called
    /// for a long system.
    fn work(&self, me: Me, given: Option<usize>, arrives: bool) {
        // Who waits for other threads in the middle of a system runs what is in their line, and this can be it. One system of
        // another place is enough then: the one below is waiting. Whoever runs that one looks again when it ends.
        let one = me == Me::Helper && INSIDE.get() > 0;
        let mut next = given.or_else(|| self.next(me, None, arrives, false));
        while let Some(i) = next {
            INSIDE.set(INSIDE.get() + 1);
            // SAFETY: `next` gave this system to this thread, here or in another one, and to no other.
            unsafe { self.system(i) };
            INSIDE.set(INSIDE.get() - 1);
            next = self.next(me, Some(i), false, one);
        }
    }

    /// Calls a thread that is not at work. The main one, when it is another, comes for a system that is already its own.
    fn call(&self, state: &mut State, who: Me, given: Option<usize>) {
        debug_assert_eq!(who == Me::Main, given.is_some());
        let run = *self;
        let task = async move {
            // A condition that waits for other threads does the same, with the state in its hands: let another thread take this.
            while HOLDS.get() {
                yield_now().await;
            }
            run.work(who, given, who != Me::Main);
        };
        state.coming += usize::from(who != Me::Main);
        match who {
            Me::Home => {
                state.home = true;
                self.scope.spawn_on_scope(task);
            }
            Me::Helper => {
                state.helpers += 1;
                self.scope.spawn(task);
            }
            Me::Main => self.scope.spawn_on_external(task),
        }
    }

    /// The state, when no thread panicked with it in its hands.
    fn hold(&self) -> Option<Held<'env>> {
        let guard = self.env.executor.state.lock().ok()?;
        HOLDS.set(true);
        Some(Held(guard))
    }

    /// The next system for this thread, which from now on is running. None: there is nothing for it now, and it leaves.
    /// `ended` is what it ran until now, and with `leaves` it goes away whatever there is.
    fn next(&self, me: Me, ended: Option<usize>, arrives: bool, leaves: bool) -> Option<usize> {
        let (env, plan) = (self.env, &self.env.executor.plan);
        let mut held = self.hold()?;
        let state = &mut *held.0;
        // SAFETY: only who holds the state looks at the conditions.
        let conditions = unsafe { &mut *env.conditions.get() };
        state.coming -= usize::from(arrives);
        if let Some(i) = ended {
            state.end(plan, i);
        }
        // Short systems go first: they set others free, and who was called has time to arrive for the long ones. For a helper
        // it is the other way around, while the thread of the schedule is at work.
        let long_first = me == Me::Helper && state.home;
        let mine = 'look: loop {
            for long in [long_first, !long_first] {
                let mut from = 0;
                while let Some(i) = find(&state.ready, &state.long, long, from) {
                    from = i + 1;
                    let mut gives = false;
                    let fits = if plan.alone.contains(i) {
                        me == Me::Home
                    } else if !plan.main.contains(i) {
                        me != Me::Main
                    } else if env.home_is_main {
                        me == Me::Home
                    } else {
                        gives = me != Me::Main;
                        me == Me::Main
                    };
                    if !(gives || fits && !leaves) || !state.can_run(plan, conditions, i) {
                        continue;
                    }
                    state.ready.remove(i);
                    // The main thread may be busy with something else for a long time, so it is not called to find out that
                    // there is nothing to do: the conditions are asked here.
                    // SAFETY: it can run, so nothing that runs now touches what its conditions read.
                    if unsafe { state.should_run(env, conditions, i) } {
                        state.start(plan, i);
                        if gives {
                            self.call(state, Me::Main, Some(i));
                            continue 'look;
                        }
                        break 'look Some(i);
                    }
                    state.completed.insert(i);
                    state.tell_dependents(plan, i);
                    // What waited for it may be ready, and may go before the others.
                    continue 'look;
                }
            }
            break None;
        };
        if mine.is_none() {
            match me {
                Me::Home => state.home = false,
                Me::Main => (),
                Me::Helper => state.helpers -= 1,
            }
        }

        // Long systems that can run now and nobody comes for.
        let (mut from, mut long) = (0, 0);
        while let Some(i) = find(&state.ready, &state.long, true, from) {
            from = i + 1;
            long += usize::from(state.can_run(plan, conditions, i));
        }
        if long > state.coming
            && mine.is_some_and(|i| !state.long.contains(i))
            && !self.busy(state, mine)
        {
            // This thread is about to be free, and takes one of them itself.
            long -= 1;
        }
        if long > state.coming && !state.home {
            self.call(state, Me::Home, None);
        }
        while long > state.coming && state.helpers < env.pool {
            self.call(state, Me::Helper, None);
        }
        // What is left is for the thread of the schedule: nobody is at work, or only it can run what is ready.
        if !state.home && !state.ready.is_clear() {
            let alone = state.how_many == 0;
            let only = |i| {
                let theirs = me == Me::Main || env.home_is_main && plan.main.contains(i);
                theirs && state.can_run(plan, conditions, i)
            };
            if alone || state.ready.ones().any(only) {
                self.call(state, Me::Home, None);
            }
        }
        mine
    }

    /// The short systems that are ready, and the one that this thread takes now, are enough work for a while.
    fn busy(&self, state: &State, mine: Option<usize>) -> bool {
        let mut sum = 0;
        let short = state.ready.ones().filter(|&i| !state.long.contains(i));
        mine.into_iter().chain(short).any(|i| {
            sum += self.env.executor.took[i].load(Relaxed);
            sum >= MEANWHILE
        })
    }

    /// Runs a system.
    ///
    /// # Safety
    /// The system is running, by the state of this run, and this thread is the one that has it.
    unsafe fn system(&self, i: usize) {
        let env = self.env;
        // SAFETY: the caller is the only one that has this system.
        let system = unsafe { &mut (*env.systems[i].get()).system };
        let start = env.measure.then(Instant::now);
        let res = if !env.executor.plan.alone.contains(i) {
            handle_errors(
                // SAFETY: nothing that runs now touches the same data, and the system is not exclusive.
                |system| unsafe { __rust_begin_short_backtrace::run_unsafe(system, env.world) },
                system,
                env.error_handler,
                "System panicked",
            )
        } else {
            // SAFETY: an exclusive system runs when nothing else does.
            let world = unsafe { env.world.world_mut() };
            if is_apply_deferred(&**system) {
                // Nothing else runs, so nobody looks at the list until it is back.
                let take = |list| Some(core::mem::replace(&mut self.hold()?.0.unapplied, list));
                let mut list = take(FixedBitSet::new()).unwrap_or_default();
                let res = apply_deferred(&list, env.systems, world, env.error_handler);
                list.clear();
                take(list);
                res
            } else {
                handle_errors(
                    |system| __rust_begin_short_backtrace::run(system, world),
                    system,
                    env.error_handler,
                    "Exclusive system panicked",
                )
            }
        };
        if let Some(start) = start {
            let now = u32::try_from(start.elapsed().as_nanos()).unwrap_or(u32::MAX);
            let took = &env.executor.took[i];
            let before = took.load(Relaxed);
            took.store(
                if before == 0 {
                    now
                } else {
                    before / 2 + now / 2
                },
                Relaxed,
            );
        }
        if let Err(payload) = res {
            *env.executor.panic_payload.lock().unwrap() = Some(payload);
        }
    }
}

impl State {
    /// Nothing that runs now stands in the way of this system or of its conditions.
    fn can_run(&self, plan: &Plan, conditions: &Conditions, i: usize) -> bool {
        if self.how_many == 0 {
            return true;
        }
        let facts = &plan.systems[i];
        !self.alone
            && !plan.alone.contains(i)
            && !(self.main && plan.main.contains(i))
            && conditions.sets_with_conditions_of_systems[i]
                .difference(&self.evaluated_sets)
                .all(|set| plan.set_condition_conflicts[set].is_disjoint(&self.running))
            && facts.condition_conflicts.is_disjoint(&self.running)
            && (self.skipped.contains(i) || facts.conflicts.is_disjoint(&self.running))
    }

    /// Asks the conditions of a system.
    ///
    /// # Safety
    /// Nothing that runs now touches what the conditions of the system, and of its sets, read.
    unsafe fn should_run(
        &mut self,
        env: &Environment,
        conditions: &mut Conditions,
        i: usize,
    ) -> bool {
        // SAFETY: a system that is ready is not running, so nobody else has it.
        let system = unsafe { &(*env.systems[i].get()).system };
        let mut yes = !self.skipped.contains(i);
        for set in conditions.sets_with_conditions_of_systems[i].ones() {
            if self.evaluated_sets.contains(set) {
                continue;
            }
            // SAFETY: by the caller.
            let met = unsafe {
                evaluate_and_fold_conditions(
                    &mut conditions.set_conditions[set],
                    env.world,
                    env.error_handler,
                    system,
                    true,
                )
            };
            if !met {
                self.skipped
                    .union_with(&conditions.systems_in_sets_with_conditions[set]);
            }
            yes &= met;
            self.evaluated_sets.insert(set);
        }
        // SAFETY: by the caller.
        let met = unsafe {
            evaluate_and_fold_conditions(
                &mut conditions.system_conditions[i],
                env.world,
                env.error_handler,
                system,
                false,
            )
        };
        if !met {
            self.skipped.insert(i);
        }
        yes && met
    }

    fn start(&mut self, plan: &Plan, i: usize) {
        self.running.insert(i);
        self.how_many += 1;
        self.alone = plan.alone.contains(i);
        self.main |= self.alone || plan.main.contains(i);
    }

    fn end(&mut self, plan: &Plan, i: usize) {
        self.running.remove(i);
        self.how_many -= 1;
        self.alone = false;
        self.main &= !(plan.alone.contains(i) || plan.main.contains(i));
        self.completed.insert(i);
        self.unapplied.insert(i);
        self.tell_dependents(plan, i);
    }

    /// A system ended or was skipped: the ones that waited only for it are ready.
    fn tell_dependents(&mut self, plan: &Plan, i: usize) {
        for &other in &plan.systems[i].dependents {
            self.waits_for[other] -= 1;
            if self.waits_for[other] == 0 && !self.completed.contains(other) {
                self.ready.insert(other);
            }
        }
    }
}

/// The first one, from this place on, that is in a set and also is (or is not) in another set of the same size.
fn find(set: &FixedBitSet, other: &FixedBitSet, inside: bool, from: usize) -> Option<usize> {
    const BITS: usize = usize::BITS as usize;
    let mut mask = usize::MAX << (from % BITS);
    for (k, (a, b)) in set
        .as_slice()
        .iter()
        .zip(other.as_slice())
        .enumerate()
        .skip(from / BITS)
    {
        let found = a & (if inside { *b } else { !b }) & mask;
        if found != 0 {
            return Some(k * BITS + found.trailing_zeros() as usize);
        }
        mask = usize::MAX;
    }
    None
}

#[cfg(all(test, not(target_arch = "wasm32"), feature = "multi_threaded"))]
mod tests {
    use alloc::vec::Vec;
    use core::{
        sync::atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering::SeqCst},
        time::Duration,
    };
    use std::{
        panic::{catch_unwind, AssertUnwindSafe},
        sync::Arc,
        thread::{self, ThreadId},
        time::Instant,
    };

    use bevy_tasks::{ComputeTaskPool, TaskPoolBuilder};

    use super::{find, FixedBitSet};
    use crate::{
        error::{BevyError, ErrorContext, FallbackErrorHandler},
        prelude::{Commands, IntoScheduleConfigs, Res, ResMut, Resource, SystemSet},
        schedule::{
            MainThreadExecutor, MultiThreadedExecutor, Schedule, SharingExecutor,
            SingleThreadedExecutor,
        },
        system::NonSendMarker,
        world::World,
    };

    type Make = fn(&mut Schedule);

    fn pool() -> &'static ComputeTaskPool {
        ComputeTaskPool::get_or_init(|| TaskPoolBuilder::new().num_threads(3).build())
    }

    fn spin(micros: u64) {
        let start = Instant::now();
        while start.elapsed() < Duration::from_micros(micros) {
            core::hint::spin_loop();
        }
    }

    #[test]
    fn finds_the_first_one() {
        let (mut a, mut b) = (
            FixedBitSet::with_capacity(200),
            FixedBitSet::with_capacity(200),
        );
        for i in [0, 5, 63, 64, 130, 199] {
            a.insert(i);
        }
        for i in [5, 6, 64, 199] {
            b.insert(i);
        }
        let all = |inside| {
            let (mut from, mut out) = (0, Vec::new());
            while let Some(i) = find(&a, &b, inside, from) {
                out.push(i);
                from = i + 1;
            }
            out
        };
        assert_eq!(all(true), [5, 64, 199]);
        assert_eq!(all(false), [0, 63, 130]);
        assert_eq!(find(&a, &b, true, 200), None);
    }

    /// A thing that systems read or change. It complains when the executor lets them do it at the same time.
    #[derive(Resource, Default)]
    struct Thing<const N: usize>(AtomicI32);
    impl<const N: usize> Thing<N> {
        fn reads(&self, what: impl FnOnce()) {
            assert!(
                self.0.fetch_add(1, SeqCst) >= 0,
                "read while somebody changes it"
            );
            what();
            self.0.fetch_sub(1, SeqCst);
        }
        fn changes(&self, what: impl FnOnce()) {
            assert_eq!(
                self.0.swap(-1, SeqCst),
                0,
                "changed while somebody has it in use"
            );
            what();
            self.0.store(0, SeqCst);
        }
    }

    #[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
    struct Name(usize);
    #[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
    struct Group(usize);

    /// What each system did in a run, with the order in which everything happened.
    struct Diary {
        clock: AtomicUsize,
        starts: Vec<AtomicUsize>,
        ends: Vec<AtomicUsize>,
        times: Vec<AtomicUsize>,
        own: Vec<AtomicBool>,
        groups: Vec<AtomicBool>,
        asked: Vec<AtomicUsize>,
        micros: Vec<u64>,
    }
    impl Diary {
        fn work(&self, i: usize) {
            self.starts[i].store(self.clock.fetch_add(1, SeqCst), SeqCst);
            self.times[i].fetch_add(1, SeqCst);
            spin(self.micros[i]);
            self.ends[i].store(self.clock.fetch_add(1, SeqCst), SeqCst);
        }
    }
    /// The systems whose commands were applied.
    #[derive(Resource, Default)]
    struct Applied(Vec<usize>);

    struct Dice(u64);
    impl Dice {
        fn below(&mut self, n: usize) -> usize {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (self.0 >> 33) as usize % n
        }
    }

    /// Schedules put together at random, run several times: what cannot run together never does, everything runs once, after
    /// what it waits for, and only if its conditions say so. `main`: the main thread, when it is another one.
    fn any_schedule(make: Make, seeds: u64, main: Option<(ThreadId, &MainThreadExecutor)>) {
        pool();
        for seed in 0..seeds {
            let mut dice = Dice(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) + 1);
            let count = 6 + dice.below(24);
            let many = |n: usize| (0..n).map(|_| AtomicUsize::new(0)).collect::<Vec<_>>();
            let yes = |n: usize| (0..n).map(|_| AtomicBool::new(true)).collect::<Vec<_>>();
            let diary = Arc::new(Diary {
                clock: AtomicUsize::new(0),
                starts: many(count),
                ends: many(count),
                times: many(count),
                own: yes(count),
                groups: yes(3),
                asked: many(3),
                micros: (0..count).map(|_| [0, 0, 1, 60, 120][dice.below(5)]).collect(),
            });
            let mut world = World::new();
            if let Some((_, executor)) = main {
                world.insert_resource(MainThreadExecutor(executor.0.clone()));
            }
            world.insert_resource(Thing::<0>::default());
            world.insert_resource(Thing::<1>::default());
            world.insert_resource(Thing::<2>::default());
            world.insert_resource(Applied::default());
            let mut schedule = Schedule::default();
            make(&mut schedule);
            for g in 0..3 {
                let d = diary.clone();
                schedule.configure_sets(Group(g).run_if(move |thing: Res<Thing<0>>| {
                    thing.reads(|| ());
                    d.asked[g].fetch_add(1, SeqCst);
                    d.groups[g].load(SeqCst)
                }));
            }
            let mut after: Vec<Vec<usize>> = Vec::new();
            let mut kinds = Vec::new();
            let mut group = Vec::new();
            let home = thread::current().id();
            let main = main.map_or(home, |(id, _)| id);
            for i in 0..count {
                let before: Vec<usize> = (0..dice.below(4))
                    .filter(|_| i > 0)
                    .map(|_| dice.below(i.max(1)))
                    .collect();
                let kind = dice.below(13);
                let g = dice.below(6);
                let d = diary.clone();
                let own = diary.clone();
                macro_rules! add {
                    ($system:expr) => {{
                        let mut system = $system
                            .in_set(Name(i))
                            .run_if(move |thing: Res<Thing<1>>| {
                                thing.reads(|| ());
                                own.own[i].load(SeqCst)
                            });
                        for &b in &before {
                            system = system.after(Name(b));
                        }
                        if g < 3 {
                            system = system.in_set(Group(g));
                        }
                        schedule.add_systems(system);
                    }};
                }
                match kind {
                    0 => add!(move |a: Res<Thing<0>>| a.reads(|| d.work(i))),
                    1 => add!(move |a: ResMut<Thing<0>>| a.changes(|| d.work(i))),
                    2 => add!(move |a: ResMut<Thing<1>>| a.changes(|| d.work(i))),
                    3 => add!(move |a: ResMut<Thing<2>>| a.changes(|| d.work(i))),
                    4 => add!(move |a: Res<Thing<0>>, b: ResMut<Thing<1>>| a
                        .reads(|| b.changes(|| d.work(i)))),
                    5 => add!(move |a: Res<Thing<1>>, b: ResMut<Thing<2>>| a
                        .reads(|| b.changes(|| d.work(i)))),
                    6 => add!(move |a: Res<Thing<2>>| a.reads(|| d.work(i))),
                    7 | 8 => add!(move || d.work(i)),
                    9 => add!(move |mut commands: Commands| {
                        d.work(i);
                        commands.queue(move |world: &mut World| {
                            world.resource_mut::<Applied>().0.push(i);
                        });
                    }),
                    10 => add!(move |_: NonSendMarker| {
                        assert_eq!(thread::current().id(), main);
                        d.work(i);
                    }),
                    // A system that waits for other threads, as everything with `par_iter` does.
                    11 => add!(move |a: Res<Thing<1>>| a.reads(|| {
                        pool().scope(|s| {
                            for _ in 0..3 {
                                s.spawn(async { spin(5) });
                            }
                        });
                        d.work(i);
                    })),
                    _ => {
                        let (known, waits) = (kinds.clone(), before.clone());
                        add!(move |world: &mut World| {
                            assert_eq!(thread::current().id(), home);
                            // The commands of what it waits for were applied.
                            let applied = &world.resource::<Applied>().0;
                            for &b in &waits {
                                if known[b] == 9 && d.times[b].load(SeqCst) == 1 {
                                    assert!(applied.contains(&b), "commands of {b} before {i}");
                                }
                            }
                            world.resource::<Thing<0>>().changes(|| d.work(i));
                        });
                    }
                }
                after.push(before);
                kinds.push(kind);
                group.push(g);
            }
            for round in 0..8 {
                diary.clock.store(1, SeqCst);
                for i in 0..count {
                    diary.own[i].store(dice.below(5) > 0, SeqCst);
                    diary.times[i].store(0, SeqCst);
                }
                for g in 0..3 {
                    diary.groups[g].store(dice.below(4) > 0, SeqCst);
                    diary.asked[g].store(0, SeqCst);
                }
                world.resource_mut::<Applied>().0.clear();
                schedule.run(&mut world);

                let at = |list: &Vec<AtomicUsize>, i: usize| list[i].load(SeqCst);
                let mut commands = Vec::new();
                for i in 0..count {
                    let say = std::format!("seed {seed}, round {round}, system {i}");
                    let runs = diary.own[i].load(SeqCst)
                        && (group[i] > 2 || diary.groups[group[i]].load(SeqCst));
                    assert_eq!(at(&diary.times, i), usize::from(runs), "{say}");
                    if !runs {
                        continue;
                    }
                    if kinds[i] == 9 {
                        commands.push(i);
                    }
                    for &b in &after[i] {
                        assert!(
                            at(&diary.times, b) == 0 || at(&diary.ends, b) < at(&diary.starts, i),
                            "{say} before {b}"
                        );
                    }
                    for k in 0..count {
                        let apart = at(&diary.times, k) == 0
                            || at(&diary.ends, k) < at(&diary.starts, i)
                            || at(&diary.ends, i) < at(&diary.starts, k);
                        assert!(
                            kinds[i] != 12 || k == i || apart,
                            "{say} at the same time as {k}"
                        );
                    }
                }
                for g in 0..3 {
                    let members = group.iter().filter(|&&x| x == g).count();
                    assert_eq!(at(&diary.asked, g), members.min(1), "seed {seed}, group {g}");
                }
                let mut applied = world.resource::<Applied>().0.clone();
                applied.sort_unstable();
                assert_eq!(applied, commands, "seed {seed}, round {round}");
            }
        }
    }
    #[test]
    fn any_schedule_shared() {
        any_schedule(|s| _ = s.set_executor(SharingExecutor::new()), 300, None);
    }
    #[test]
    fn any_schedule_as_the_others_do() {
        any_schedule(|s| _ = s.set_executor(MultiThreadedExecutor::new()), 60, None);
        any_schedule(|s| _ = s.set_executor(SingleThreadedExecutor::new()), 60, None);
    }
    /// The same from a thread that is not the main one, as the drawing does.
    #[test]
    fn any_schedule_from_another_thread() {
        let (main, here) = (MainThreadExecutor::new(), thread::current().id());
        let make: Make = |s| _ = s.set_executor(SharingExecutor::new());
        thread::scope(|s| {
            let other = s.spawn(|| any_schedule(make, 200, Some((here, &main))));
            let ticker = main.0.ticker().unwrap();
            while !other.is_finished() {
                if !ticker.try_tick() {
                    thread::yield_now();
                }
            }
            other.join().unwrap();
        });
    }

    fn shared() -> Schedule {
        pool();
        let mut schedule = Schedule::default();
        schedule.set_executor(SharingExecutor::new());
        schedule
    }

    /// Two systems that take long run at the same time once that is known, and short ones do not leave the thread.
    #[test]
    fn calls_a_thread_only_for_what_takes_long() {
        static INSIDE: AtomicUsize = AtomicUsize::new(0);
        static TOGETHER: AtomicUsize = AtomicUsize::new(0);
        static ELSEWHERE: AtomicUsize = AtomicUsize::new(0);
        fn long() {
            INSIDE.fetch_add(1, SeqCst);
            let start = Instant::now();
            let mut met = false;
            while start.elapsed() < Duration::from_millis(2) {
                met |= INSIDE.load(SeqCst) == 2;
            }
            INSIDE.fetch_sub(1, SeqCst);
            TOGETHER.fetch_add(usize::from(met), SeqCst);
        }
        let mut schedule = shared();
        schedule.add_systems((long, || long()));
        let home = thread::current().id();
        for _ in 0..40 {
            schedule.add_systems(move || {
                ELSEWHERE.fetch_add(usize::from(thread::current().id() != home), SeqCst);
            });
        }
        let mut world = World::new();
        schedule.run(&mut world);
        // Nothing is known in the first run.
        assert_eq!((TOGETHER.load(SeqCst), ELSEWHERE.load(SeqCst)), (0, 0));
        for _ in 0..30 {
            schedule.run(&mut world);
        }
        assert!(
            TOGETHER.load(SeqCst) > 30,
            "{} of 60",
            TOGETHER.load(SeqCst)
        );
    }

    /// From another thread, what only the main thread may run goes to it, and exclusive systems do not.
    #[test]
    fn the_main_thread_runs_only_what_is_its_own() {
        pool();
        let main = MainThreadExecutor::new();
        let here = thread::current().id();
        let count = Arc::new(AtomicUsize::new(0));
        let mut schedule = shared();
        for i in 0..12 {
            let (a, b, c) = (count.clone(), count.clone(), count.clone());
            schedule.add_systems(
                (
                    move |_: NonSendMarker| {
                        assert_eq!(thread::current().id(), here);
                        a.fetch_add(1, SeqCst);
                    },
                    move |_: &mut World| {
                        assert_ne!(thread::current().id(), here);
                        b.fetch_add(1, SeqCst);
                    },
                    move || {
                        spin(if i % 3 == 0 { 80 } else { 1 });
                        c.fetch_add(1, SeqCst);
                    },
                )
                    .chain_ignore_deferred(),
            );
        }
        let mut world = World::new();
        world.insert_resource(MainThreadExecutor(main.0.clone()));
        let done = AtomicBool::new(false);
        thread::scope(|s| {
            let other = s.spawn(|| {
                for _ in 0..40 {
                    schedule.run(&mut world);
                }
                done.store(true, SeqCst);
            });
            let ticker = main.0.ticker().unwrap();
            while !done.load(SeqCst) && !other.is_finished() {
                if !ticker.try_tick() {
                    thread::yield_now();
                }
            }
            other.join().unwrap();
        });
        assert_eq!(count.load(SeqCst), 40 * 36);
    }

    /// The main thread may be in the middle of something long: who finds one of its systems, and sees that it has nothing to do
    /// now, goes on without it.
    #[test]
    fn the_main_thread_is_not_called_for_nothing() {
        let main = MainThreadExecutor::new();
        let count = Arc::new(AtomicUsize::new(0));
        let c = count.clone();
        let mut schedule = shared();
        schedule.add_systems(
            (
                (|_: NonSendMarker| ()).run_if(|| false),
                move || _ = c.fetch_add(1, SeqCst),
            )
                .chain_ignore_deferred(),
        );
        let mut world = World::new();
        world.insert_resource(MainThreadExecutor(main.0.clone()));
        let alone = thread::scope(|s| {
            let other = s.spawn(|| (0..20).for_each(|_| schedule.run(&mut world)));
            let start = Instant::now();
            while !other.is_finished() && start.elapsed() < Duration::from_secs(5) {
                thread::yield_now();
            }
            let alone = other.is_finished();
            // Let it end.
            let ticker = main.0.ticker().unwrap();
            while !other.is_finished() {
                ticker.try_tick();
            }
            alone
        });
        assert!(alone, "it waited for the main thread");
        assert_eq!(count.load(SeqCst), 20);
    }

    /// A condition that waits for other threads runs what is in their line, and that can be a call of this same schedule.
    #[test]
    fn a_condition_may_wait_for_other_threads() {
        let count = Arc::new(AtomicUsize::new(0));
        let mut schedule = shared();
        for _ in 0..12 {
            let c = count.clone();
            schedule.add_systems(
                (move || {
                    spin(70);
                    c.fetch_add(1, SeqCst);
                })
                .run_if(|| {
                    pool().scope(|s| {
                        for _ in 0..6 {
                            s.spawn(async { spin(10) });
                        }
                    });
                    true
                }),
            );
        }
        let mut world = World::new();
        for _ in 0..60 {
            schedule.run(&mut world);
        }
        assert_eq!(count.load(SeqCst), 60 * 12);
    }

    /// Errors and panics of systems and conditions go to the error handler, and what it throws comes out of the run. The
    /// schedule works again after that.
    #[test]
    fn errors_go_to_the_handler() {
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        fn count(_: BevyError, _: ErrorContext) {
            CALLS.fetch_add(1, SeqCst);
        }
        fn throw(_: BevyError, _: ErrorContext) {
            panic!("thrown");
        }
        let ran = Arc::new(AtomicUsize::new(0));
        let mut world = World::new();
        let mut bad = shared();
        let r = ran.clone();
        bad.add_systems(
            (
                || -> Result<(), BevyError> { Err(BevyError::ignore("")) },
                || panic!("a system"),
                move || {
                    r.fetch_add(1, SeqCst);
                },
            )
                .chain(),
        );
        world.insert_resource(FallbackErrorHandler(count));
        bad.run(&mut world);
        assert_eq!((CALLS.load(SeqCst), ran.load(SeqCst)), (2, 1));
        world.insert_resource(FallbackErrorHandler(throw));
        let thrown = catch_unwind(AssertUnwindSafe(|| bad.run(&mut world))).unwrap_err();
        assert_eq!(thrown.downcast_ref::<&str>(), Some(&"thrown"));
        // What comes after still ran, and the next run has everything again.
        assert_eq!(ran.load(SeqCst), 2);
        world.insert_resource(FallbackErrorHandler(count));
        bad.run(&mut world);
        assert_eq!((CALLS.load(SeqCst), ran.load(SeqCst)), (4, 3));

        let mut condition = shared();
        let r = ran.clone();
        let system = move || {
            r.fetch_add(1, SeqCst);
        };
        condition.add_systems(system.run_if(|| -> bool { panic!("a condition") }));
        condition.run(&mut world);
        assert_eq!((CALLS.load(SeqCst), ran.load(SeqCst)), (5, 3));
        world.insert_resource(FallbackErrorHandler(throw));
        let thrown = catch_unwind(AssertUnwindSafe(|| condition.run(&mut world))).unwrap_err();
        assert_eq!(thrown.downcast_ref::<&str>(), Some(&"thrown"));
    }

    /// A schedule inside a system of another one, as the passes of a camera are.
    #[test]
    fn one_schedule_inside_another() {
        let count = Arc::new(AtomicUsize::new(0));
        let mut world = World::new();
        let mut inner = shared();
        let mut outer = shared();
        for _ in 0..10 {
            let (a, b) = (count.clone(), count.clone());
            inner.add_systems(move || {
                spin(60);
                a.fetch_add(1, SeqCst);
            });
            outer.add_systems(move || {
                spin(60);
                b.fetch_add(1, SeqCst);
            });
        }
        let inner = std::sync::Mutex::new(inner);
        outer.add_systems(move |world: &mut World| inner.lock().unwrap().run(world));
        for _ in 0..40 {
            outer.run(&mut world);
        }
        assert_eq!(count.load(SeqCst), 40 * 20);
    }
}
