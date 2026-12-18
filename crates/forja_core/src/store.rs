//! Store listing as project data (S5): everything a store page needs lives in `store/`, edited by the AI, the CLI and
//! the Publish screen like any other project file. Rules: docs/STORE_RULES.md (Lara, S7).
//!
//! - `store/store.json`: languages, links, category, credential **names** (never the content), Play track and rollout,
//!   Apple options.
//! - `store/listings/<lang>.json`: the texts of one store language (pt-BR, en-US): title, subtitle, short, full,
//!   keywords, promo, whats_new.
//! - `store/screenshots/<apple|google>/<device>/<lang|all>/01.png…`: in name order; `all` serves every language that
//!   has no folder of its own. Google feature graphic: `store/screenshots/google/feature_graphic/<lang|all>.png`.
//! - `store/preview/apple/<iphone|ipad>/<lang|all>.mp4`: App Store preview video.
//! - `store/forms/*.json`: the answers to the store forms; a missing answer is an error, never a guess.
//!
//! `validate` only reads file headers (image size and alpha, video size and length): nothing is decoded.
use crate::ops::Res;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{collections::BTreeMap, io::{Read, Seek, SeekFrom}, path::{Path, PathBuf}};

pub const DIR: &str = "store";

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Shop { Google, Apple }
impl Shop {
    pub fn name(self) -> &'static str { match self { Shop::Google => "Google Play", Shop::Apple => "App Store" } }
    pub fn key(self) -> &'static str { match self { Shop::Google => "google", Shop::Apple => "apple" } }
}

/// `store/store.json`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Settings {
    /// Stores this game goes to
    pub stores: Vec<Shop>,
    /// Store language used where a translation is missing, like pt-BR. Empty = the first file in store/listings
    #[serde(skip_serializing_if = "String::is_empty")]
    pub default_language: String,
    /// Privacy policy page, with https://
    pub privacy_url: String,
    /// Support page, with https:// (App Store: required)
    pub support_url: String,
    /// Marketing page, with https:// (optional)
    #[serde(skip_serializing_if = "String::is_empty")]
    pub marketing_url: String,
    /// App Store copyright, like "2026 Studio Name"
    pub copyright: String,
    /// Google Play contact email shown on the store page (required)
    pub contact_email: String,
    pub category: Category,
    /// Names of the store credentials saved with `forja store login` (S1). Never the key itself
    pub credential: Credentials,
    pub google: GoogleSettings,
    pub apple: AppleSettings,
}
impl Default for Settings {
    fn default() -> Self {
        Self { stores: vec![Shop::Google, Shop::Apple], default_language: String::new(), privacy_url: String::new(), support_url: String::new(),
            marketing_url: String::new(), copyright: String::new(), contact_email: String::new(), category: Category::default(),
            credential: Credentials::default(), google: GoogleSettings::default(), apple: AppleSettings::default() }
    }
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Category {
    /// App Store category id from the store list (store tool, action categories), like GAMES
    #[serde(skip_serializing_if = "String::is_empty")]
    pub apple: String,
    /// App Store secondary category id (optional)
    #[serde(skip_serializing_if = "String::is_empty")]
    pub apple_secondary: String,
    /// Google Play category name. Play has no API for it: it is set on the site and kept here to show the step
    #[serde(skip_serializing_if = "String::is_empty")]
    pub google: String,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Credentials {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub google: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub apple: String,
}

#[derive(Serialize, Deserialize, JsonSchema, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Track { #[default] Internal, Closed, Open, Production }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct GoogleSettings {
    /// internal, closed, open or production
    pub track: Track,
    /// Share of players who get the new version on production, 0 to 1
    pub rollout: f32,
    /// App icon 512 x 512 PNG, up to 1024 KB (path inside the project)
    #[serde(skip_serializing_if = "String::is_empty")]
    pub icon: String,
    /// Promo video: one YouTube address (Forja does not upload to YouTube)
    #[serde(skip_serializing_if = "String::is_empty")]
    pub video_url: String,
}
impl Default for GoogleSettings { fn default() -> Self { Self { track: Track::Internal, rollout: 1.0, icon: String::new(), video_url: String::new() } } }

#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct AppleSettings {
    /// The game runs on iPad: the iPad 13-inch screenshots become required
    pub ipad: bool,
    /// TestFlight groups that get each new build
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub testflight_groups: Vec<String>,
}

/// `store/listings/<lang>.json`: the texts of one store language. Every field is optional here; `validate` says
/// which store needs it.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Texts {
    /// App name on the store page (both stores)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// App Store subtitle
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    /// Google Play short description
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short: Option<String>,
    /// Full description, plain text (both stores)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full: Option<String>,
    /// App Store keywords, comma-separated with no spaces
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keywords: Option<String>,
    /// App Store promotional text (changes with no new version)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub promo: Option<String>,
    /// What's new in this version (both stores)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub whats_new: Option<String>,
}

/// Screenshot and video slots. `w`, `h` = accepted portrait sizes (landscape swaps them); empty = checked by rule.
pub struct Device { pub shop: Shop, pub name: &'static str, pub label: &'static str, pub sizes: &'static [(u32, u32)], pub min: usize, pub max: usize, pub required: bool }
pub const DEVICES: [Device; 8] = [
    Device { shop: Shop::Google, name: "phone", label: "Phone", sizes: &[], min: 2, max: 8, required: true },
    Device { shop: Shop::Google, name: "tablet_7", label: "7-inch tablet", sizes: &[], min: 4, max: 8, required: false },
    Device { shop: Shop::Google, name: "tablet_10", label: "10-inch tablet", sizes: &[], min: 4, max: 8, required: false },
    Device { shop: Shop::Apple, name: "iphone_6_3", label: "iPhone with Dynamic Island (medium)", sizes: &[(1206, 2622), (1179, 2556)], min: 1, max: 10, required: true },
    Device { shop: Shop::Apple, name: "iphone_6_9", label: "iPhone with Dynamic Island (large)", sizes: &[(1320, 2868), (1290, 2796), (1260, 2736)], min: 1, max: 10, required: false },
    Device { shop: Shop::Apple, name: "iphone_6_5", label: "iPhone 6.5-inch", sizes: &[], min: 1, max: 10, required: false },
    Device { shop: Shop::Apple, name: "ipad_13", label: "iPad 13-inch", sizes: &[(2064, 2752), (2048, 2732)], min: 1, max: 10, required: false },
    Device { shop: Shop::Google, name: "feature_graphic", label: "Feature graphic", sizes: &[(1024, 500)], min: 1, max: 1, required: true },
];
pub fn device(shop: Shop, name: &str) -> Option<&'static Device> { DEVICES.iter().find(|d| d.shop == shop && d.name == name) }

/// One store language's screenshots for one device, in store order.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Shots { pub shop: Shop, pub device: String, pub lang: String, pub files: Vec<String> }

/// App Store preview video of one language.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Preview { pub device: String, pub lang: String, pub file: String }

/// Everything in `store/`, read once.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Store {
    pub settings: Settings,
    pub listings: BTreeMap<String, Texts>,
    /// Folders as they are on disk (lang may be "all")
    pub shots: Vec<Shots>,
    pub previews: Vec<Preview>,
    pub forms: Forms,
    /// Files that could not be read, with the reason (they come back as errors in validate)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub broken: Vec<(String, String)>,
}

/// `store/forms/*.json`. None = the file does not exist yet.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Forms {
    pub age_rating: Option<AgeRating>,
    pub export_compliance: Option<ExportCompliance>,
    pub ads: Option<Ads>,
    pub review: Option<Review>,
    pub privacy: Option<Privacy>,
    pub data_safety: Option<DataSafety>,
}

/// Who answered and when: Forja never answers a form by itself.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Answered {
    /// Date the answers were checked, YYYY-MM-DD
    pub checked_on: String,
    /// "user": only the person answers these questions
    pub answered_by: String,
    /// For a form done on the store site: the date the user did it there
    #[serde(skip_serializing_if = "String::is_empty")]
    pub done_on_site: String,
}

/// Apple age rating (`ageRatingDeclarations`), with Apple's field names. Missing answers are errors.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct AgeRating {
    #[serde(flatten)]
    pub answered: Answered,
    /// The 13 frequency questions: NONE, INFREQUENT_OR_MILD or FREQUENT_OR_INTENSE
    pub frequency: BTreeMap<String, String>,
    /// The 13 yes or no questions
    pub yes_no: BTreeMap<String, bool>,
    /// Made for Kids age band; null = not made for kids. The key must be there
    pub kids_age_band: Option<Option<String>>,
    /// NONE, NINE_PLUS, THIRTEEN_PLUS, SIXTEEN_PLUS, EIGHTEEN_PLUS or UNRATED
    pub age_rating_override: String,
    /// Optional page that explains the rating, with https://
    #[serde(skip_serializing_if = "String::is_empty")]
    pub developer_age_rating_info_url: String,
}
pub const AGE_FREQUENCY: [&str; 13] = ["alcoholTobaccoOrDrugUseOrReferences", "contests", "gamblingSimulated", "gunsOrOtherWeapons", "medicalOrTreatmentInformation",
    "profanityOrCrudeHumor", "sexualContentOrNudity", "sexualContentGraphicAndNudity", "horrorOrFearThemes", "matureOrSuggestiveThemes", "violenceCartoonOrFantasy",
    "violenceRealistic", "violenceRealisticProlongedGraphicOrSadistic"];
pub const AGE_YES_NO: [&str; 13] = ["advertising", "gambling", "healthOrWellnessTopics", "lootBox", "messagingAndChat", "parentalControls", "ageAssurance",
    "socialMedia", "socialMediaAgeRestricted", "sharedLocation", "datingAndRelationships", "unrestrictedWebAccess", "userGeneratedContent"];
const FREQUENCY_VALUES: [&str; 5] = ["NONE", "INFREQUENT_OR_MILD", "FREQUENT_OR_INTENSE", "INFREQUENT", "FREQUENT"];
const OVERRIDE_VALUES: [&str; 6] = ["NONE", "NINE_PLUS", "THIRTEEN_PLUS", "SIXTEEN_PLUS", "EIGHTEEN_PLUS", "UNRATED"];

/// Apple export compliance (encryption).
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct ExportCompliance {
    #[serde(flatten)]
    pub answered: Answered,
    /// Does the game use encryption (HTTPS counts)?
    pub uses_encryption: Option<bool>,
    /// Is that encryption exempt (only the system's HTTPS, for example)? Needed when uses_encryption is true
    pub exempt: Option<bool>,
    /// Why, in the person's words
    #[serde(skip_serializing_if = "String::is_empty")]
    pub why: String,
    /// Needed when the encryption is not exempt (appEncryptionDeclarations)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declaration: Option<EncryptionDeclaration>,
}
impl ExportCompliance {
    /// The build field `usesNonExemptEncryption`, once answered.
    pub fn uses_non_exempt(&self) -> Option<bool> { match self.uses_encryption? { false => Some(false), true => Some(!self.exempt?) } }
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct EncryptionDeclaration {
    pub app_description: String,
    pub contains_proprietary_cryptography: Option<bool>,
    pub contains_third_party_cryptography: Option<bool>,
    pub available_on_french_store: Option<bool>,
}

/// Ads (Play "Contains ads" is a site step; Apple takes ads through the age rating and App Privacy).
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Ads {
    #[serde(flatten)]
    pub answered: Answered,
    /// The game shows ads (from any SDK too)
    pub contains_ads: Option<bool>,
    /// The game tracks players across other companies' apps or sites
    pub tracking: Option<bool>,
}

/// App Store review information (`appStoreReviewDetails`).
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Review {
    #[serde(flatten)]
    pub answered: Answered,
    pub contact_first_name: String,
    pub contact_last_name: String,
    pub contact_email: String,
    /// With + and the country code, like +55 11 91234 5678
    pub contact_phone: String,
    /// Notes for the reviewer, up to 4000 bytes
    #[serde(skip_serializing_if = "String::is_empty")]
    pub notes: String,
    /// The reviewer needs an account to play
    pub demo_account_required: Option<bool>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub demo_account_name: String,
    /// Name of the credential (forja store login) that holds the demo password. Never the password itself
    #[serde(skip_serializing_if = "String::is_empty")]
    pub demo_account_password_credential: String,
}

/// What the game collects. Forja makes the Play Data safety rows and the Apple App Privacy checklist from it.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Privacy {
    #[serde(flatten)]
    pub answered: Answered,
    /// Does the game or any SDK in it collect any data at all?
    pub collects_data: Option<bool>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<PrivacyItem>,
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct PrivacyItem {
    /// Data type, like email, device_id, purchase_history, crash_logs
    pub data_type: String,
    /// What it is used for, like app_functionality, analytics, third_party_ads
    pub purposes: Vec<String>,
    pub linked_to_user: Option<bool>,
    pub tracking: Option<bool>,
    /// The player can choose not to give it
    pub optional: Option<bool>,
    /// Which part collects it: the game or an SDK (ads, analytics, crash, sign-in, purchases)
    #[serde(skip_serializing_if = "String::is_empty")]
    pub sdk: String,
}

/// Play Data safety answers, as the rows of the CSV Play Console exports and imports (help answer 10787469: one row
/// per response; columns Question ID, Response, Response value, Answer requirement, Human-friendly question label).
/// Start from the CSV exported in Play Console (App content, Data safety, Export to CSV) with `from_csv`.
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct DataSafety {
    #[serde(flatten)]
    pub answered: Answered,
    /// The header line of the exported CSV, kept as it came (the help page does not spell it out)
    pub header: Vec<String>,
    pub rows: Vec<SafetyRow>,
}
#[derive(Serialize, Deserialize, JsonSchema, Clone, Debug, Default, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct SafetyRow {
    /// Question id, like PSL_DATA_TYPES_PERSONAL
    pub question: String,
    /// Response id, like PSL_NAME (empty for a question without response ids)
    #[serde(skip_serializing_if = "String::is_empty")]
    pub response: String,
    /// TRUE, FALSE, empty, or the text answer
    pub value: String,
    /// REQUIRED, OPTIONAL, MULTIPLE_CHOICE, SINGLE_CHOICE or MAYBE_REQUIRED, as the CSV says
    #[serde(skip_serializing_if = "String::is_empty")]
    pub requirement: String,
    /// The question in words, as the CSV says
    #[serde(skip_serializing_if = "String::is_empty")]
    pub label: String,
}

/// Splits CSV text into rows of fields (quotes and "" inside quotes, as spreadsheets write them).
fn csv_rows(text: &str) -> Vec<Vec<String>> {
    let (mut rows, mut row, mut cell, mut quoted) = (vec![], vec![], String::new(), false);
    let mut it = text.chars().peekable();
    while let Some(c) = it.next() {
        match (c, quoted) {
            ('"', true) if it.peek() == Some(&'"') => { cell.push('"'); it.next(); }
            ('"', _) => quoted = !quoted,
            (',', false) => row.push(std::mem::take(&mut cell)),
            ('\r', false) => {}
            ('\n', false) => { row.push(std::mem::take(&mut cell)); rows.push(std::mem::take(&mut row)); }
            (c, _) => cell.push(c),
        }
    }
    if !cell.is_empty() || !row.is_empty() { row.push(cell); rows.push(row); }
    rows.retain(|r| r.iter().any(|c| !c.trim().is_empty()));
    rows
}

impl DataSafety {
    /// Rows from the CSV Play Console exports. The answers stay unanswered until the person checks them.
    pub fn from_csv(text: &str) -> Res<DataSafety> {
        let mut rows = csv_rows(text.trim_start_matches('\u{feff}'));
        if rows.is_empty() { return Err("the CSV is empty".into()); }
        let header = rows.remove(0);
        if header.len() < 4 || !header[0].to_lowercase().contains("question") { return Err("this is not the Data safety CSV: the first column should be the question id".into()); }
        let cell = |r: &Vec<String>, i: usize| r.get(i).map(|s| s.trim().to_string()).unwrap_or_default();
        Ok(DataSafety { answered: Answered::default(), header,
            rows: rows.iter().map(|r| SafetyRow { question: cell(r, 0), response: cell(r, 1), value: cell(r, 2), requirement: cell(r, 3), label: cell(r, 4) }).collect() })
    }
    /// The CSV to import in Play Console (or send with the API), with the header it came with.
    pub fn to_csv(&self) -> String {
        let q = |s: &str| if s.contains([',', '"', '\n']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s.to_string() };
        let mut out = self.header.iter().map(|h| q(h)).collect::<Vec<_>>().join(",") + "\n";
        for r in &self.rows {
            let mut cells = vec![q(&r.question), q(&r.response), q(&r.value), q(&r.requirement)];
            if self.header.len() > 4 { cells.push(q(&r.label)); }
            out += &cells.join(","); out.push('\n');
        }
        out
    }
}

fn read_json<T: serde::de::DeserializeOwned>(p: &Path) -> Result<Option<T>, String> {
    let Ok(s) = std::fs::read_to_string(p) else { return Ok(None) };
    serde_json::from_str(&s).map(Some).map_err(|e| e.to_string())
}

fn sorted_files(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().flatten()
        .filter(|e| e.path().is_file()).filter_map(|e| e.file_name().to_str().map(String::from)).filter(|n| !n.starts_with('.')).collect();
    v.sort();
    v
}
fn sorted_dirs(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir).into_iter().flatten().flatten()
        .filter(|e| e.path().is_dir()).filter_map(|e| e.file_name().to_str().map(String::from)).filter(|n| !n.starts_with('.')).collect();
    v.sort();
    v
}

/// Reads `store/`. A project without it gives an empty store (validate says what is missing).
pub fn load(root: &Path) -> Store {
    let base = root.join(DIR);
    let mut st = Store::default();
    let mut broken = vec![];
    match read_json::<Settings>(&base.join("store.json")) { Ok(s) => st.settings = s.unwrap_or_default(), Err(e) => broken.push(("store/store.json".into(), e)) }
    for f in sorted_files(&base.join("listings")) {
        let Some(lang) = f.strip_suffix(".json") else { continue };
        match read_json::<Texts>(&base.join("listings").join(&f)) { Ok(Some(t)) => { st.listings.insert(lang.into(), t); } Ok(None) => {} Err(e) => broken.push((format!("store/listings/{f}"), e)) }
    }
    for shop in [Shop::Google, Shop::Apple] {
        let sd = base.join("screenshots").join(shop.key());
        for dev in sorted_dirs(&sd) {
            if dev == "feature_graphic" {
                for f in sorted_files(&sd.join(&dev)) {
                    let lang = f.rsplit_once('.').map_or(f.as_str(), |(a, _)| a).to_string();
                    st.shots.push(Shots { shop, device: dev.clone(), lang, files: vec![format!("store/screenshots/{}/{dev}/{f}", shop.key())] });
                }
                continue;
            }
            for lang in sorted_dirs(&sd.join(&dev)) {
                let files = sorted_files(&sd.join(&dev).join(&lang)).into_iter().map(|f| format!("store/screenshots/{}/{dev}/{lang}/{f}", shop.key())).collect();
                st.shots.push(Shots { shop, device: dev.clone(), lang, files });
            }
        }
    }
    let pd = base.join("preview").join("apple");
    for dev in sorted_dirs(&pd) {
        for f in sorted_files(&pd.join(&dev)) {
            let lang = f.rsplit_once('.').map_or(f.as_str(), |(a, _)| a).to_string();
            st.previews.push(Preview { device: dev.clone(), lang, file: format!("store/preview/apple/{dev}/{f}") });
        }
    }
    let fd = base.join("forms");
    macro_rules! form { ($field:ident, $file:literal) => {
        match read_json(&fd.join($file)) { Ok(v) => st.forms.$field = v, Err(e) => broken.push((format!("store/forms/{}", $file), e)) }
    }; }
    form!(age_rating, "age_rating.json");
    form!(export_compliance, "export_compliance.json");
    form!(ads, "ads.json");
    form!(review, "review.json");
    form!(privacy, "privacy.json");
    form!(data_safety, "data_safety.json");
    st.broken = broken;
    st
}

impl Store {
    /// Store languages: the listing files, the default language first.
    pub fn languages(&self) -> Vec<String> {
        let mut v: Vec<String> = self.listings.keys().cloned().collect();
        let d = self.default_language();
        if let Some(i) = v.iter().position(|l| *l == d) { let x = v.remove(i); v.insert(0, x); }
        v
    }
    pub fn default_language(&self) -> String {
        if !self.settings.default_language.is_empty() { return self.settings.default_language.clone(); }
        self.listings.keys().next().cloned().unwrap_or_default()
    }
    pub fn targets(&self, shop: Shop) -> bool { self.settings.stores.contains(&shop) }
    /// The screenshots a language really uses on a device: its own folder, else `all`.
    pub fn shots_for(&self, shop: Shop, device: &str, lang: &str) -> Option<&Shots> {
        let mine = |l: &str| self.shots.iter().find(|s| s.shop == shop && s.device == device && s.lang == l);
        mine(lang).or_else(|| mine("all"))
    }
}

/// One problem: stable `code`, where it is (store, language, field or file) and how to fix it.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Issue {
    /// error blocks a send; warning never does (the store decides)
    pub level: &'static str,
    pub code: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub store: Option<Shop>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub lang: String,
    /// Field or file
    pub field: String,
    pub message: String,
    pub fix: String,
}

/// What only the store knows, when the check runs with a connection (plan). Offline: None.
#[derive(Clone, Debug, Default)]
pub struct Known {
    /// The App Store already has a version of this app (what's new becomes required, and is not allowed on the first)
    pub apple_has_version: Option<bool>,
    /// App Store category ids from `GET /v1/appCategories`
    pub apple_categories: Option<Vec<String>>,
}

fn chars(s: &str) -> usize { s.chars().count() }
fn url_ok(u: &str) -> bool { (u.starts_with("https://") || u.starts_with("http://")) && u.len() > 10 && !u.contains(char::is_whitespace) }
fn email_ok(e: &str) -> bool { let Some((a, b)) = e.split_once('@') else { return false }; !a.is_empty() && b.contains('.') && !b.starts_with('.') && !e.contains(char::is_whitespace) }
fn phone_ok(p: &str) -> bool { p.starts_with('+') && p.chars().filter(char::is_ascii_digit).count() >= 8 && p[1..].chars().all(|c| c.is_ascii_digit() || " -()".contains(c)) }
fn date_ok(d: &str) -> bool { let b = d.as_bytes(); b.len() == 10 && b[4] == b'-' && b[7] == b'-' && d.chars().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit()) }

/// Words the stores forbid or flag in texts (STORE_RULES §1 warnings).
const PLAY_RANKING: [&str; 8] = ["#1", "best", "top", "popular", "app of the year", "best of play", "% off", "free for limited time"];
const PLAY_SHORT_EXTRA: [&str; 5] = ["new", "discount", "sale", "million downloads", "download now"];

/// Checks the whole store folder against docs/STORE_RULES.md. `known` adds what only the store knows (plan).
pub fn validate(root: &Path, st: &Store, known: &Known) -> Vec<Issue> {
    let mut out: Vec<Issue> = vec![];
    let mut add = |level: &'static str, code: &'static str, store: Option<Shop>, lang: &str, field: &str, message: String, fix: &str| {
        out.push(Issue { level, code, store, lang: lang.into(), field: field.into(), message, fix: fix.into() });
    };
    for (f, e) in &st.broken { add("error", "store_bad_file", None, "", f, format!("{f} could not be read: {e}"), "fix the JSON; the store tool guide (guide store) shows each field"); }
    if st.settings.stores.is_empty() { add("error", "store_missing", None, "", "stores", "store.json lists no store".into(), "set \"stores\": [\"google\", \"apple\"] (or only one)"); }
    let (g, a) = (st.targets(Shop::Google), st.targets(Shop::Apple));
    let langs = st.languages();
    if langs.is_empty() { add("error", "store_missing", None, "", "store/listings", "there is no store language yet".into(), "create store/listings/<lang>.json, like store/listings/en-US.json, with the title and descriptions"); }
    if !st.settings.default_language.is_empty() && !st.listings.contains_key(&st.settings.default_language) {
        add("error", "store_missing", None, &st.settings.default_language, "default_language", format!("the default language {} has no store/listings/{}.json", st.settings.default_language, st.settings.default_language), "create that file or change default_language");
    }

    // Texts (§1, §5).
    for lang in &langs {
        let t = &st.listings[lang];
        let mut text = |shop: Shop, field: &str, v: &Option<String>, min: usize, max: usize, required: bool, bytes: bool| {
            let v = v.as_deref().map(str::trim).unwrap_or("");
            if v.is_empty() {
                if required { add("error", "store_missing", Some(shop), lang, field, format!("{} needs the {field} in {lang}", shop.name()), "write it in the language file of store/listings"); }
                return;
            }
            let (n, unit) = if bytes { (v.len(), "bytes") } else { (chars(v), "characters") };
            if n > max { add("error", "store_too_long", Some(shop), lang, field, format!("{field} in {lang} is too long for {}: {n} of {max} {unit}. Cut {}", shop.name(), n - max), "shorten it"); }
            if n < min { add("error", "store_too_short", Some(shop), lang, field, format!("{field} in {lang} is too short for {}: {n} of at least {min} {unit}", shop.name()), "write a longer one"); }
        };
        if g {
            text(Shop::Google, "title", &t.title, 0, 30, true, false);
            text(Shop::Google, "short", &t.short, 0, 80, true, false);
            text(Shop::Google, "full", &t.full, 0, 4000, true, false);
            text(Shop::Google, "whats_new", &t.whats_new, 0, 500, false, false);
        }
        if a {
            text(Shop::Apple, "title", &t.title, 2, 30, true, false);
            text(Shop::Apple, "subtitle", &t.subtitle, 0, 30, false, false);
            text(Shop::Apple, "full", &t.full, 0, 4000, true, false);
            text(Shop::Apple, "keywords", &t.keywords, 0, 100, true, true);
            text(Shop::Apple, "promo", &t.promo, 0, 170, false, false);
            text(Shop::Apple, "whats_new", &t.whats_new, 0, 4000, false, false);
            match (known.apple_has_version, t.whats_new.as_deref().is_some_and(|w| !w.trim().is_empty())) {
                (Some(true), false) => add("error", "store_missing", Some(Shop::Apple), lang, "whats_new", format!("the App Store needs what's new in {lang} from the second version on"), "write what changed in this version"),
                (Some(false), true) => add("error", "store_not_allowed", Some(Shop::Apple), lang, "whats_new", "the App Store does not take what's new on the first version".into(), "leave whats_new empty until the second version"),
                _ => {}
            }
            if let Some(k) = t.keywords.as_deref() {
                let words: Vec<&str> = k.split(',').map(str::trim).filter(|w| !w.is_empty()).collect();
                for w in &words {
                    if chars(w) <= 2 { add("error", "store_keyword_short", Some(Shop::Apple), lang, "keywords", format!("the keyword \"{w}\" has 2 letters or less"), "use keywords with more than 2 letters"); }
                }
                if k.contains(", ") { add("warning", "store_keyword_space", Some(Shop::Apple), lang, "keywords", "spaces after the commas use bytes for nothing".into(), "write the keywords separated by commas only"); }
                let lower = |s: &Option<String>| s.as_deref().unwrap_or("").to_lowercase();
                let (title, sub) = (lower(&t.title), lower(&t.subtitle));
                for w in &words {
                    let lw = w.to_lowercase();
                    if ["app", "game", "games", "apps"].contains(&lw.as_str()) || lw.contains('#') || lw.contains('@') {
                        add("warning", "store_keyword_waste", Some(Shop::Apple), lang, "keywords", format!("\"{w}\" does not help search on the App Store"), "remove it: app, game, # and @ are not used");
                    } else if title.split(|c: char| !c.is_alphanumeric()).any(|x| x == lw) || sub.split(|c: char| !c.is_alphanumeric()).any(|x| x == lw) {
                        add("warning", "store_keyword_repeat", Some(Shop::Apple), lang, "keywords", format!("\"{w}\" is already in the name or subtitle"), "use another word: the name and subtitle already count for search");
                    }
                }
            }
        }
        // Warnings: the store decides (§1).
        if g {
            for (field, v) in [("title", &t.title), ("short", &t.short), ("full", &t.full)] {
                let low = v.as_deref().unwrap_or("").to_lowercase();
                let bad = PLAY_RANKING.iter().chain(if field == "short" { PLAY_SHORT_EXTRA.iter() } else { [].iter() })
                    .find(|w| low.split(|c: char| !c.is_alphanumeric() && c != '#' && c != '%').any(|x| x == **w) || (w.contains(' ') || w.contains('%')) && low.contains(*w));
                if let Some(w) = bad { add("warning", "store_play_words", Some(Shop::Google), lang, field, format!("\"{w}\" in the {field} can be refused by Google Play (ranking, price or call to action words)"), "say what the game is instead"); }
                if field == "title" && v.as_deref().is_some_and(|x| x.chars().any(|c| c as u32 >= 0x1F300) || (x.chars().filter(|c| c.is_alphabetic()).count() > 3 && x.chars().filter(|c| c.is_alphabetic()).all(char::is_uppercase))) {
                    add("warning", "store_play_title", Some(Shop::Google), lang, "title", "Google Play refuses emojis and ALL CAPS in the name, unless it is the brand".into(), "write the name in normal letters");
                }
            }
        }
        for (field, v) in [("full", &t.full)] {
            let words: Vec<String> = v.as_deref().unwrap_or("").to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| chars(w) > 3).map(String::from).collect();
            let mut count: BTreeMap<&str, usize> = BTreeMap::new();
            for w in &words { *count.entry(w).or_default() += 1; }
            let dense: Vec<&str> = count.iter().filter(|(_, n)| **n > 3 && words.len() < 400).map(|(w, _)| *w).take(3).collect();
            if !dense.is_empty() { add("warning", "store_keyword_stuffing", None, lang, field, format!("{} repeated more than 3 times reads as keyword stuffing", dense.join(", ")), "say it once or twice"); }
        }
    }

    // Links and contact (§5).
    let s = &st.settings;
    for (field, v, req) in [("privacy_url", &s.privacy_url, a || g), ("support_url", &s.support_url, a), ("marketing_url", &s.marketing_url, false)] {
        if v.is_empty() { if req { add("error", "store_missing", if field == "support_url" { Some(Shop::Apple) } else { None }, "", field, format!("{field} is missing"), "put the whole address, with https://"); } }
        else if !url_ok(v) { add("error", "store_bad_url", None, "", field, format!("{field} \"{v}\" is not a full address"), "use the whole address, with https://"); }
    }
    if g {
        if s.contact_email.is_empty() { add("error", "store_missing", Some(Shop::Google), "", "contact_email", "Google Play needs a contact email".into(), "set contact_email in store/store.json"); }
        else if !email_ok(&s.contact_email) { add("error", "store_bad_email", Some(Shop::Google), "", "contact_email", format!("\"{}\" is not an email", s.contact_email), "fix the address"); }
        if !(0.0..=1.0).contains(&s.google.rollout) || s.google.rollout == 0.0 { add("error", "store_bad_value", Some(Shop::Google), "", "google.rollout", format!("rollout {} must be above 0 and up to 1", s.google.rollout), "use 0.1 for 10% of the players, 1 for all"); }
        if s.category.google.is_empty() { add("warning", "store_site_step", Some(Shop::Google), "", "category.google", "the Google Play category is set on the Play Console site (no API)".into(), "choose it there and write its name in category.google, to keep track"); }
        if !s.google.video_url.is_empty() && !(s.google.video_url.contains("youtube.com/watch") || s.google.video_url.contains("youtu.be/")) {
            add("error", "store_bad_url", Some(Shop::Google), "", "google.video_url", "the promo video must be one YouTube video address".into(), "use a youtube.com/watch?v= address, not a playlist or channel");
        }
        if s.credential.google.is_empty() { add("warning", "store_no_credential", Some(Shop::Google), "", "credential.google", "no Google Play credential name yet: status, plan and push cannot reach the store".into(), "run forja store login google and write the name in credential.google"); }
    }
    if a {
        if s.copyright.trim().is_empty() { add("error", "store_missing", Some(Shop::Apple), "", "copyright", "the App Store needs a copyright line".into(), "write it like \"2026 Studio Name\""); }
        if s.category.apple.is_empty() { add("error", "store_missing", Some(Shop::Apple), "", "category.apple", "the App Store needs a category".into(), "pick one with the store tool, action categories, and write its id in category.apple"); }
        else if let Some(list) = &known.apple_categories {
            for (field, id) in [("category.apple", &s.category.apple), ("category.apple_secondary", &s.category.apple_secondary)] {
                if !id.is_empty() && !list.contains(id) { add("error", "store_bad_category", Some(Shop::Apple), "", field, format!("the App Store has no category \"{id}\""), "pick one from the list of the store tool, action categories"); }
            }
        }
        if s.credential.apple.is_empty() { add("warning", "store_no_credential", Some(Shop::Apple), "", "credential.apple", "no App Store credential name yet: status, plan and push cannot reach the store".into(), "run forja store login apple and write the name in credential.apple"); }
    }

    // Images and video (§2, §5).
    for sh in &st.shots {
        let Some(dev) = device(sh.shop, &sh.device) else {
            add("error", "store_bad_device", Some(sh.shop), &sh.lang, &format!("store/screenshots/{}/{}", sh.shop.key(), sh.device), format!("{} has no screenshot slot \"{}\"", sh.shop.name(), sh.device), "use one of the folders the guide lists");
            continue;
        };
        if sh.lang != "all" && !st.listings.contains_key(&sh.lang) {
            add("warning", "store_shot_lang", Some(sh.shop), &sh.lang, &format!("store/screenshots/{}/{}/{}", sh.shop.key(), sh.device, sh.lang), format!("screenshots for {} but there is no store/listings/{}.json", sh.lang, sh.lang), "add that language or move the images to all");
        }
        if dev.sizes.is_empty() && dev.shop == Shop::Apple { add("warning", "store_shot_unchecked", Some(sh.shop), &sh.lang, &sh.device, format!("the sizes of {} are not in docs/STORE_RULES.md yet: not checked", dev.label), "use iphone_6_3 and iphone_6_9, which are checked"); }
        for f in &sh.files { image_rules(root, sh.shop, dev, f, &sh.lang, &mut add); }
    }
    for shop in [Shop::Google, Shop::Apple].into_iter().filter(|x| st.targets(*x)) {
        for dev in DEVICES.iter().filter(|d| d.shop == shop) {
            let needed = dev.required || (dev.name == "ipad_13" && st.settings.apple.ipad);
            for lang in &langs {
                let n = st.shots_for(shop, dev.name, lang).map_or(0, |s| s.files.len());
                let what = if dev.name == "feature_graphic" { "feature graphic".to_string() } else { format!("{} screenshots", dev.label) };
                if n == 0 && needed { add("error", "store_shot_count", Some(shop), lang, dev.name, format!("{} needs the {what} in {lang}", shop.name()), "make the final images in store/screenshots/ from the raw prints in store/captures/ (the store_capture tool takes them)"); }
                else if n > 0 && (n < dev.min || n > dev.max) { add("error", "store_shot_count", Some(shop), lang, dev.name, format!("{} takes {} to {} {what}; {lang} has {n}", shop.name(), dev.min, dev.max), "add or remove images"); }
            }
        }
    }
    if g && !s.google.icon.is_empty() { icon_rules(root, &s.google.icon, &mut add); }
    else if g { add("error", "store_missing", Some(Shop::Google), "", "google.icon", "Google Play needs a 512 x 512 icon".into(), "put a 512 x 512 PNG in the project and its path in google.icon"); }
    for p in &st.previews { preview_rules(root, p, &mut add); }

    // Forms (§3, §4): a missing answer is an error, never a guess.
    let f = &st.forms;
    let who = |a: &Answered, file: &str, add: &mut Add| {
        if a.answered_by != "user" { add("error", "store_form_unanswered", None, "", file, format!("{file} was not answered by the user (answered_by)"), "only the person answers the store forms: ask them, then set answered_by to \"user\""); }
        if !date_ok(&a.checked_on) { add("error", "store_form_unanswered", None, "", file, format!("{file} has no checked_on date"), "set checked_on to the day the answers were checked, YYYY-MM-DD"); }
    };
    let missing_form = |file: &str, shop: Option<Shop>, add: &mut Add| {
        add("error", "store_form_missing", shop, "", file, format!("{file} is missing"), "ask the user the questions of that form (guide store) and save the answers");
    };
    if a {
        match &f.age_rating {
            None => missing_form("store/forms/age_rating.json", Some(Shop::Apple), &mut add),
            Some(r) => {
                who(&r.answered, "store/forms/age_rating.json", &mut add);
                for q in AGE_FREQUENCY {
                    match r.frequency.get(q) {
                        None => add("error", "store_form_unanswered", Some(Shop::Apple), "", &format!("age_rating.frequency.{q}"), format!("age rating question {q} has no answer"), "answer NONE, INFREQUENT_OR_MILD or FREQUENT_OR_INTENSE"),
                        Some(v) if !FREQUENCY_VALUES.contains(&v.as_str()) => add("error", "store_bad_value", Some(Shop::Apple), "", &format!("age_rating.frequency.{q}"), format!("\"{v}\" is not an answer for {q}"), "answer NONE, INFREQUENT_OR_MILD or FREQUENT_OR_INTENSE"),
                        _ => {}
                    }
                }
                for q in AGE_YES_NO { if !r.yes_no.contains_key(q) { add("error", "store_form_unanswered", Some(Shop::Apple), "", &format!("age_rating.yes_no.{q}"), format!("age rating question {q} has no answer"), "answer true or false"); } }
                for k in r.frequency.keys().filter(|k| !AGE_FREQUENCY.contains(&k.as_str())).chain(r.yes_no.keys().filter(|k| !AGE_YES_NO.contains(&k.as_str()))) {
                    add("error", "store_bad_value", Some(Shop::Apple), "", &format!("age_rating.{k}"), format!("\"{k}\" is not a question of the age rating"), "use the field names the guide lists");
                }
                if r.kids_age_band.is_none() { add("error", "store_form_unanswered", Some(Shop::Apple), "", "age_rating.kids_age_band", "Made for Kids has no answer".into(), "set kids_age_band to null (not made for kids) or the age band"); }
                if r.age_rating_override.is_empty() { add("error", "store_form_unanswered", Some(Shop::Apple), "", "age_rating.age_rating_override", "the age rating override has no answer".into(), "answer NONE unless the person wants a higher rating"); }
                else if !OVERRIDE_VALUES.contains(&r.age_rating_override.as_str()) { add("error", "store_bad_value", Some(Shop::Apple), "", "age_rating.age_rating_override", format!("\"{}\" is not an override", r.age_rating_override), "use NONE, NINE_PLUS, THIRTEEN_PLUS, SIXTEEN_PLUS, EIGHTEEN_PLUS or UNRATED"); }
                if !r.developer_age_rating_info_url.is_empty() && !url_ok(&r.developer_age_rating_info_url) { add("error", "store_bad_url", Some(Shop::Apple), "", "age_rating.developer_age_rating_info_url", "the age rating page is not a full address".into(), "use the whole address, with https://"); }
            }
        }
        match &f.export_compliance {
            None => missing_form("store/forms/export_compliance.json", Some(Shop::Apple), &mut add),
            Some(e) => {
                who(&e.answered, "store/forms/export_compliance.json", &mut add);
                if e.uses_encryption.is_none() { add("error", "store_form_unanswered", Some(Shop::Apple), "", "export_compliance.uses_encryption", "does the game use encryption? (HTTPS counts)".into(), "answer true or false"); }
                if e.uses_encryption == Some(true) && e.exempt.is_none() { add("error", "store_form_unanswered", Some(Shop::Apple), "", "export_compliance.exempt", "is the encryption exempt?".into(), "answer true or false; only the system's HTTPS is usually exempt, but the person decides"); }
                if e.uses_non_exempt() == Some(true) {
                    match &e.declaration {
                        None => add("error", "store_form_unanswered", Some(Shop::Apple), "", "export_compliance.declaration", "encryption that is not exempt needs the declaration".into(), "fill app_description and the three yes or no answers"),
                        Some(d) => {
                            if d.app_description.trim().is_empty() { add("error", "store_form_unanswered", Some(Shop::Apple), "", "export_compliance.declaration.app_description", "the encryption declaration has no description".into(), "describe how the game uses encryption"); }
                            for (k, v) in [("contains_proprietary_cryptography", d.contains_proprietary_cryptography), ("contains_third_party_cryptography", d.contains_third_party_cryptography), ("available_on_french_store", d.available_on_french_store)] {
                                if v.is_none() { add("error", "store_form_unanswered", Some(Shop::Apple), "", &format!("export_compliance.declaration.{k}"), format!("{k} has no answer"), "answer true or false"); }
                            }
                        }
                    }
                }
            }
        }
        match &f.review {
            None => missing_form("store/forms/review.json", Some(Shop::Apple), &mut add),
            Some(r) => {
                who(&r.answered, "store/forms/review.json", &mut add);
                for (k, v) in [("contact_first_name", &r.contact_first_name), ("contact_last_name", &r.contact_last_name)] {
                    if v.trim().is_empty() { add("error", "store_form_unanswered", Some(Shop::Apple), "", &format!("review.{k}"), format!("the review contact has no {k}"), "write the contact of the person Apple calls"); }
                }
                if !email_ok(&r.contact_email) { add("error", "store_bad_email", Some(Shop::Apple), "", "review.contact_email", "the review contact needs a valid email".into(), "write the email Apple's reviewers use"); }
                if !phone_ok(&r.contact_phone) { add("error", "store_bad_phone", Some(Shop::Apple), "", "review.contact_phone", "the review phone needs + and the country code".into(), "write it like +55 11 91234 5678"); }
                if r.notes.len() > 4000 { add("error", "store_too_long", Some(Shop::Apple), "", "review.notes", format!("the review notes have {} of 4000 bytes", r.notes.len()), "shorten them"); }
                match r.demo_account_required {
                    None => add("error", "store_form_unanswered", Some(Shop::Apple), "", "review.demo_account_required", "does the reviewer need an account to play?".into(), "answer true or false"),
                    Some(true) => {
                        if r.demo_account_name.trim().is_empty() { add("error", "store_form_unanswered", Some(Shop::Apple), "", "review.demo_account_name", "the demo account has no user name".into(), "write the demo user name"); }
                        if r.demo_account_password_credential.trim().is_empty() { add("error", "store_form_unanswered", Some(Shop::Apple), "", "review.demo_account_password_credential", "the demo password needs a credential name".into(), "save the password with forja store login (it goes to the Keychain) and write only its name here"); }
                    }
                    Some(false) => {}
                }
            }
        }
    }
    match &f.ads {
        None => missing_form("store/forms/ads.json", None, &mut add),
        Some(x) => {
            who(&x.answered, "store/forms/ads.json", &mut add);
            if x.contains_ads.is_none() { add("error", "store_form_unanswered", None, "", "ads.contains_ads", "does the game show ads (from any SDK too)?".into(), "answer true or false"); }
            if x.tracking.is_none() { add("error", "store_form_unanswered", None, "", "ads.tracking", "does the game track players across other companies' apps or sites?".into(), "answer true or false"); }
            if g && x.contains_ads.is_some() && x.answered.done_on_site.is_empty() { add("warning", "store_site_step", Some(Shop::Google), "", "ads.done_on_site", "Google Play's \"Contains ads\" is answered on the Play Console site (no API)".into(), "answer it there, then set done_on_site to that date"); }
            if x.contains_ads == Some(false) && ads_service_on(root) { add("warning", "store_ads_mismatch", None, "", "ads.contains_ads", "forja.json turns on the ads service, but ads.json says the game has no ads".into(), "check with the person"); }
        }
    }
    match &f.privacy {
        None => missing_form("store/forms/privacy.json", None, &mut add),
        Some(p) => {
            who(&p.answered, "store/forms/privacy.json", &mut add);
            match p.collects_data {
                None => add("error", "store_form_unanswered", None, "", "privacy.collects_data", "does the game (or an SDK in it) collect any data?".into(), "answer true or false"),
                Some(true) if p.items.is_empty() => add("error", "store_form_unanswered", None, "", "privacy.items", "collects_data is true but no data type is listed".into(), "list each data type with its purposes"),
                _ => {}
            }
            for (i, it) in p.items.iter().enumerate() {
                let at = format!("privacy.items[{i}]");
                if it.data_type.trim().is_empty() { add("error", "store_form_unanswered", None, "", &at, format!("{at} has no data_type"), "write which data it is"); }
                if it.purposes.is_empty() { add("error", "store_form_unanswered", None, "", &at, format!("{at} ({}) has no purpose", it.data_type), "say what it is used for"); }
                for (k, v) in [("linked_to_user", it.linked_to_user), ("tracking", it.tracking), ("optional", it.optional)] {
                    if v.is_none() { add("error", "store_form_unanswered", None, "", &format!("{at}.{k}"), format!("{at} ({}) has no answer for {k}", it.data_type), "answer true or false"); }
                }
            }
            if a && p.answered.done_on_site.is_empty() { add("warning", "store_site_step", Some(Shop::Apple), "", "privacy.done_on_site", "Apple's App Privacy is filled on the App Store Connect site (no API); the store tool makes the checklist".into(), "fill it there, then set done_on_site to that date"); }
        }
    }
    if g {
        match &f.data_safety {
            None => missing_form("store/forms/data_safety.json", Some(Shop::Google), &mut add),
            Some(d) => {
                who(&d.answered, "store/forms/data_safety.json", &mut add);
                if d.rows.is_empty() || d.header.is_empty() { add("error", "store_form_unanswered", Some(Shop::Google), "", "data_safety.rows", "the Data safety answers are empty".into(), "export the CSV in Play Console (App content, Data safety, Export to CSV), bring it in with the store tool (action data_safety_import) and answer it with the person"); }
                let mut single: BTreeMap<&str, usize> = BTreeMap::new();
                for (i, r) in d.rows.iter().enumerate() {
                    let at = format!("data_safety.rows[{i}]");
                    if r.question.trim().is_empty() { add("error", "store_bad_value", Some(Shop::Google), "", &at, format!("row {i} has no question id"), "copy the question id from the CSV"); }
                    if !["", "TRUE", "FALSE"].contains(&r.value.as_str()) { add("error", "store_bad_value", Some(Shop::Google), "", &at, format!("{} {}: \"{}\" is not TRUE, FALSE or empty", r.question, r.response, r.value), "use TRUE, FALSE or leave it empty"); }
                    if r.requirement == "REQUIRED" && r.value.is_empty() { add("error", "store_form_unanswered", Some(Shop::Google), "", &at, format!("{} {} is required and has no answer", r.question, r.response), "answer TRUE or FALSE with the person"); }
                    if r.requirement == "SINGLE_CHOICE" && r.value == "TRUE" { *single.entry(r.question.as_str()).or_default() += 1; }
                }
                for (q, n) in single.into_iter().filter(|(_, n)| *n > 1) { add("error", "store_bad_value", Some(Shop::Google), "", "data_safety.rows", format!("{q} takes one answer; {n} are TRUE"), "leave only one TRUE"); }
            }
        }
        add("warning", "store_site_step", Some(Shop::Google), "", "content_rating", "Google Play's content rating (IARC), target audience and sign-in details are answered on the Play Console site (no API)".into(), "answer them there; the age_rating answers help with the IARC questions");
    }
    out
}

fn ads_service_on(root: &Path) -> bool {
    std::fs::read_to_string(root.join("forja.json")).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.pointer("/services/admob").cloned()).is_some_and(|x| !x.is_null() && x != Value::Bool(false))
}

type Add<'a> = dyn FnMut(&'static str, &'static str, Option<Shop>, &str, &str, String, &str) + 'a;

fn image_rules(root: &Path, shop: Shop, dev: &Device, f: &str, lang: &str, add: &mut Add) {
    let ext = f.rsplit('.').next().unwrap_or("").to_lowercase();
    if !["png", "jpg", "jpeg"].contains(&ext.as_str()) { add("error", "store_shot_format", Some(shop), lang, f, format!("{f} is not PNG or JPEG"), "save it as PNG"); return; }
    let p = root.join(f);
    let bytes = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
    let Some(img) = image_info(&p) else { add("error", "store_shot_format", Some(shop), lang, f, format!("{f} could not be read as an image"), "save it again as PNG"); return };
    let (w, h) = (img.width, img.height);
    let (short, long) = (w.min(h), w.max(h));
    let bad = |add: &mut Add, why: String| add("error", "store_shot_size", Some(shop), lang, f, format!("{f}: {w} x {h}. {why}"), "make it again at the right size, starting from a raw print in store/captures/");
    if !dev.sizes.is_empty() {
        if !dev.sizes.iter().any(|(a, b)| (w, h) == (*a, *b) || (w, h) == (*b, *a)) {
            let list: Vec<String> = dev.sizes.iter().map(|(a, b)| format!("{a} x {b}")).collect();
            bad(add, format!("The {} slot needs {}", dev.label, list.join(" or ")));
        }
    } else if shop == Shop::Google {
        let (lo, hi) = if dev.name == "phone" { (320, 3840) } else { (1080, 7680) };
        if short < lo || long > hi { bad(add, format!("Each side must be from {lo} to {hi} px")); }
        if dev.name == "phone" && long as f32 > short as f32 * 2.3 { bad(add, "The long side can be at most 2.3 times the short side".into()); }
        if dev.name != "phone" && ((long as f32 / short.max(1) as f32) - 16.0 / 9.0).abs() > 0.02 { bad(add, "Tablet screenshots are 16:9 or 9:16".into()); }
    }
    // Every final store image goes without alpha (STORE_RULES §2); Google Play only says it for the feature graphic.
    if img.alpha { add("error", "store_shot_alpha", Some(shop), lang, f, format!("{f} has transparency (alpha); store images go without it"), "save it without alpha (a solid background)"); }
    if shop == Shop::Google && bytes > 8 * 1024 * 1024 { add("error", "store_shot_size", Some(shop), lang, f, format!("{f} has {:.1} MB; Google Play takes up to 8 MB", bytes as f64 / 1048576.0), "save it smaller (PNG with fewer colors or JPEG)"); }
}

fn icon_rules(root: &Path, path: &str, add: &mut Add) {
    let p = root.join(path);
    let Some(img) = image_info(&p).filter(|i| i.png) else { add("error", "store_shot_format", Some(Shop::Google), "", "google.icon", format!("{path} is not a PNG that can be read"), "use a 512 x 512 PNG"); return };
    if (img.width, img.height) != (512, 512) { add("error", "store_shot_size", Some(Shop::Google), "", "google.icon", format!("the icon is {} x {}; Google Play needs 512 x 512", img.width, img.height), "make a 512 x 512 version"); }
    let kb = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0) / 1024;
    if kb > 1024 { add("error", "store_shot_size", Some(Shop::Google), "", "google.icon", format!("the icon has {kb} KB; Google Play takes up to 1024 KB"), "save it smaller"); }
}

fn preview_rules(root: &Path, p: &Preview, add: &mut Add) {
    let f = &p.file;
    let ext = f.rsplit('.').next().unwrap_or("").to_lowercase();
    if !["mov", "m4v", "mp4"].contains(&ext.as_str()) { add("error", "store_preview", Some(Shop::Apple), &p.lang, f, format!("{f} is not .mov, .m4v or .mp4"), "export it as H.264 .mp4"); return; }
    let want: (u32, u32) = match p.device.as_str() { "iphone" => (886, 1920), "ipad" => (1200, 1600), _ => { add("error", "store_bad_device", Some(Shop::Apple), &p.lang, f, format!("there is no preview slot \"{}\"", p.device), "use preview/apple/iphone or preview/apple/ipad"); return } };
    let path = root.join(f);
    let mb = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0) as f64 / 1048576.0;
    if mb > 500.0 { add("error", "store_preview", Some(Shop::Apple), &p.lang, f, format!("{f} has {mb:.0} MB; the App Store takes up to 500 MB"), "export it smaller"); }
    let Some(v) = video_info(&path) else { add("error", "store_preview", Some(Shop::Apple), &p.lang, f, format!("{f} could not be read as a video"), "export it again as H.264 .mp4"); return };
    if !(15.0..=30.0).contains(&v.seconds) { add("error", "store_preview", Some(Shop::Apple), &p.lang, f, format!("{f} lasts {:.1} s; the App Store takes 15 to 30 s", v.seconds), "cut or lengthen it"); }
    if (v.width, v.height) != want && (v.height, v.width) != want { add("error", "store_preview", Some(Shop::Apple), &p.lang, f, format!("{f} is {} x {}; the {} preview is {} x {}", v.width, v.height, p.device, want.0, want.1), "make it again at that size (store_capture tool)"); }
}

/// Size and transparency of a PNG or JPEG, from its header only.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImageInfo { pub width: u32, pub height: u32, pub alpha: bool, pub png: bool }

pub fn image_info(p: &Path) -> Option<ImageInfo> {
    let mut f = std::fs::File::open(p).ok()?;
    let mut head = [0u8; 8];
    f.read_exact(&mut head).ok()?;
    if head == *b"\x89PNG\r\n\x1a\n" {
        // IHDR first; then chunks until IDAT: a tRNS chunk also means transparency.
        let mut alpha = false;
        let (mut w, mut h) = (0, 0);
        loop {
            let mut ch = [0u8; 8];
            if f.read_exact(&mut ch).is_err() { break; }
            let len = u32::from_be_bytes([ch[0], ch[1], ch[2], ch[3]]) as u64;
            let kind = &ch[4..8];
            if kind == b"IHDR" {
                let mut d = [0u8; 13];
                f.read_exact(&mut d).ok()?;
                w = u32::from_be_bytes([d[0], d[1], d[2], d[3]]);
                h = u32::from_be_bytes([d[4], d[5], d[6], d[7]]);
                alpha = d[9] == 4 || d[9] == 6;
                f.seek(SeekFrom::Current(len as i64 - 13 + 4)).ok()?;
            } else if kind == b"tRNS" { alpha = true; break; }
            else if kind == b"IDAT" || kind == b"IEND" { break; }
            else { f.seek(SeekFrom::Current(len as i64 + 4)).ok()?; }
        }
        return (w > 0 && h > 0).then_some(ImageInfo { width: w, height: h, alpha, png: true });
    }
    if head[0] == 0xFF && head[1] == 0xD8 {
        // JPEG: walk the markers to the frame header (SOF0..SOF15, not DHT, JPG or DAC).
        f.seek(SeekFrom::Start(2)).ok()?;
        loop {
            let mut m = [0u8; 4];
            f.read_exact(&mut m).ok()?;
            if m[0] != 0xFF { return None; }
            let len = u16::from_be_bytes([m[2], m[3]]) as i64;
            if (0xC0..=0xCF).contains(&m[1]) && ![0xC4, 0xC8, 0xCC].contains(&m[1]) {
                let mut d = [0u8; 5];
                f.read_exact(&mut d).ok()?;
                let h = u16::from_be_bytes([d[1], d[2]]) as u32;
                let w = u16::from_be_bytes([d[3], d[4]]) as u32;
                return Some(ImageInfo { width: w, height: h, alpha: false, png: false });
            }
            f.seek(SeekFrom::Current(len - 2)).ok()?;
        }
    }
    None
}

/// Length and picture size of an MP4 or MOV, from the `moov` box only (the video data is not read).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VideoInfo { pub seconds: f64, pub width: u32, pub height: u32 }

pub fn video_info(p: &Path) -> Option<VideoInfo> {
    let mut f = std::fs::File::open(p).ok()?;
    let end = f.metadata().ok()?.len();
    let mut at = 0u64;
    while at + 8 <= end {
        f.seek(SeekFrom::Start(at)).ok()?;
        let mut h = [0u8; 16];
        f.read_exact(&mut h[..8]).ok()?;
        let mut size = u32::from_be_bytes([h[0], h[1], h[2], h[3]]) as u64;
        let mut head = 8;
        if size == 1 { f.read_exact(&mut h[8..16]).ok()?; size = u64::from_be_bytes(h[8..16].try_into().ok()?); head = 16; }
        if size == 0 { size = end - at; }
        if size < head { return None; }
        if &h[4..8] == b"moov" {
            if size > 64 * 1024 * 1024 { return None; }
            let mut moov = vec![0u8; (size - head) as usize];
            f.read_exact(&mut moov).ok()?;
            return parse_moov(&moov);
        }
        at += size;
    }
    None
}

fn boxes(b: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    let mut i = 0usize;
    std::iter::from_fn(move || {
        if i + 8 > b.len() { return None; }
        let size = u32::from_be_bytes(b[i..i + 4].try_into().ok()?) as usize;
        if size < 8 || i + size > b.len() { return None; }
        let r = (&b[i + 4..i + 8], &b[i + 8..i + size]);
        i += size;
        Some(r)
    })
}

fn parse_moov(moov: &[u8]) -> Option<VideoInfo> {
    let u32_at = |b: &[u8], i: usize| -> Option<u32> { Some(u32::from_be_bytes(b.get(i..i + 4)?.try_into().ok()?)) };
    let u64_at = |b: &[u8], i: usize| -> Option<u64> { Some(u64::from_be_bytes(b.get(i..i + 8)?.try_into().ok()?)) };
    let mut seconds = None;
    let (mut w, mut h) = (0, 0);
    for (kind, body) in boxes(moov) {
        if kind == b"mvhd" {
            let (scale, dur) = if body.first()? == &1 { (u32_at(body, 20)?, u64_at(body, 24)?) } else { (u32_at(body, 12)?, u32_at(body, 16)? as u64) };
            if scale > 0 { seconds = Some(dur as f64 / scale as f64); }
        } else if kind == b"trak" {
            for (k, tk) in boxes(body) {
                if k == b"tkhd" && tk.len() >= 8 {
                    let (tw, th) = (u32_at(tk, tk.len() - 8)? >> 16, u32_at(tk, tk.len() - 4)? >> 16);
                    if tw > 0 && th > 0 && w == 0 { (w, h) = (tw, th); }
                }
            }
        }
    }
    Some(VideoInfo { seconds: seconds?, width: w, height: h })
}

/// Steps only the person can do on the store sites (no API), for `plan` and the Publish screen.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct SiteStep { pub store: Shop, pub id: &'static str, pub what: String, pub done_on: String }

pub fn site_steps(st: &Store) -> Vec<SiteStep> {
    let mut v = vec![];
    if st.targets(Shop::Google) {
        let ads = st.forms.ads.as_ref();
        v.push(SiteStep { store: Shop::Google, id: "google:category", what: if st.settings.category.google.is_empty() { "Choose the app category in Play Console (Store settings)".into() } else { format!("Set the category to \"{}\" in Play Console (Store settings)", st.settings.category.google) }, done_on: String::new() });
        v.push(SiteStep { store: Shop::Google, id: "google:contains_ads", what: match ads.and_then(|a| a.contains_ads) { Some(true) => "Answer \"Contains ads: yes\" in Play Console (App content)".into(), Some(false) => "Answer \"Contains ads: no\" in Play Console (App content)".into(), None => "Answer \"Contains ads\" in Play Console (App content)".into() }, done_on: ads.map(|a| a.answered.done_on_site.clone()).unwrap_or_default() });
        v.push(SiteStep { store: Shop::Google, id: "google:content_rating", what: "Answer the content rating questionnaire (IARC) in Play Console".into(), done_on: String::new() });
        v.push(SiteStep { store: Shop::Google, id: "google:target_audience", what: "Answer target audience and content in Play Console (App content)".into(), done_on: String::new() });
        v.push(SiteStep { store: Shop::Google, id: "google:privacy_policy", what: format!("Put the privacy policy link in Play Console (App content): {}", st.settings.privacy_url), done_on: String::new() });
    }
    if st.targets(Shop::Apple) {
        v.push(SiteStep { store: Shop::Apple, id: "apple:app_privacy", what: "Fill App Privacy in App Store Connect with the checklist made from store/forms/privacy.json".into(), done_on: st.forms.privacy.as_ref().map(|p| p.answered.done_on_site.clone()).unwrap_or_default() });
    }
    v
}

/// The App Privacy checklist to click on Apple's site, made from privacy.json.
pub fn apple_privacy_checklist(p: &Privacy) -> Vec<String> {
    if p.collects_data == Some(false) { return vec!["Data collection: \"No, we do not collect data from this app\"".into()]; }
    p.items.iter().map(|i| format!("{}: purposes {}; linked to the user: {}; used for tracking: {}", i.data_type, i.purposes.join(", "),
        yes(i.linked_to_user), yes(i.tracking))).collect()
}
fn yes(b: Option<bool>) -> &'static str { match b { Some(true) => "yes", Some(false) => "no", None => "not answered" } }

/// New empty forms to fill (never answered: the person answers). Writes only the files that do not exist.
pub fn init(root: &Path) -> Res<Vec<PathBuf>> {
    let base = root.join(DIR);
    let mut made = vec![];
    let mut put = |rel: &str, v: Value| -> Res<()> {
        let p = base.join(rel);
        if p.exists() { return Ok(()); }
        crate::ops::write(&p, &(serde_json::to_string_pretty(&v).unwrap() + "\n"))?;
        made.push(p);
        Ok(())
    };
    put("store.json", serde_json::to_value(Settings::default()).unwrap())?;
    let unanswered = serde_json::json!({"checked_on": "", "answered_by": ""});
    let mut age = unanswered.clone();
    age["frequency"] = serde_json::json!({});
    age["yes_no"] = serde_json::json!({});
    put("forms/age_rating.json", age)?;
    for f in ["export_compliance", "ads", "review", "privacy", "data_safety"] { put(&format!("forms/{f}.json"), unanswered.clone())?; }
    Ok(made)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    struct Tmp(PathBuf);
    impl Drop for Tmp { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
    fn tmp(name: &str) -> Tmp {
        let d = std::env::temp_dir().join(format!("forja-store-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        Tmp(d)
    }
    fn w(root: &Path, rel: &str, v: Value) { crate::ops::write(&root.join(rel), &v.to_string()).unwrap(); }
    /// A PNG header with the size and color type given (enough for image_info).
    fn png(root: &Path, rel: &str, wd: u32, ht: u32, color: u8) {
        let mut b = b"\x89PNG\r\n\x1a\n".to_vec();
        b.extend(13u32.to_be_bytes()); b.extend(b"IHDR"); b.extend(wd.to_be_bytes()); b.extend(ht.to_be_bytes()); b.extend([8, color, 0, 0, 0]); b.extend([0; 4]);
        b.extend(0u32.to_be_bytes()); b.extend(b"IDAT"); b.extend([0; 4]);
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, b).unwrap();
    }
    fn codes(v: &[Issue]) -> Vec<&str> { v.iter().filter(|i| i.level == "error").map(|i| i.code).collect() }
    fn find<'a>(v: &'a [Issue], code: &str, field: &str) -> Option<&'a Issue> { v.iter().find(|i| i.code == code && i.field.contains(field)) }

    #[test]
    fn empty_project_says_what_is_missing() {
        let t = tmp("empty");
        let v = validate(&t.0, &load(&t.0), &Known::default());
        assert!(codes(&v).contains(&"store_missing"));
        assert!(codes(&v).contains(&"store_form_missing"));
    }

    #[test]
    fn texts_limits_bytes_and_urls() {
        let t = tmp("texts");
        w(&t.0, "store/store.json", json!({"privacy_url": "example.com/privacy", "support_url": "https://example.com", "copyright": "2026 Studio", "contact_email": "a@b.co", "category": {"apple": "GAMES"}}));
        // 34 bytes of "ação," x 6 = 6 * 7 = 42 chars... keywords: 17 x "ação" = 17*6 + 16 commas = 118 bytes, 84 chars.
        let kw = vec!["ação"; 17].join(",");
        w(&t.0, "store/listings/pt-BR.json", json!({"title": "A".repeat(31), "short": "Um jogo", "full": "Descrição", "keywords": kw, "whats_new": "x"}));
        let st = load(&t.0);
        let v = validate(&t.0, &st, &Known { apple_has_version: Some(false), apple_categories: Some(vec!["GAMES".into()]) });
        let k = find(&v, "store_too_long", "keywords").expect("keywords count bytes");
        assert!(k.message.contains("118 of 100 bytes"), "{}", k.message);
        assert!(find(&v, "store_too_long", "title").is_some_and(|i| i.store == Some(Shop::Google)));
        assert!(find(&v, "store_bad_url", "privacy_url").is_some());
        assert!(find(&v, "store_not_allowed", "whats_new").is_some(), "no what's new on the first App Store version");
        let v = validate(&t.0, &st, &Known { apple_has_version: Some(true), apple_categories: Some(vec!["GAMES_ACTION".into()]) });
        assert!(find(&v, "store_bad_category", "category.apple").is_some());
        assert!(find(&v, "store_not_allowed", "whats_new").is_none());
    }

    #[test]
    fn screenshots_sizes_alpha_counts_and_all_folder() {
        let t = tmp("shots");
        w(&t.0, "store/store.json", json!({"stores": ["apple", "google"]}));
        w(&t.0, "store/listings/en-US.json", json!({"title": "Game"}));
        w(&t.0, "store/listings/pt-BR.json", json!({"title": "Jogo"}));
        png(&t.0, "store/screenshots/apple/iphone_6_3/all/01.png", 1206, 2622, 2);
        png(&t.0, "store/screenshots/apple/iphone_6_3/pt-BR/01.png", 1206, 2622, 6);
        png(&t.0, "store/screenshots/apple/iphone_6_9/all/01.png", 1000, 2000, 2);
        png(&t.0, "store/screenshots/google/phone/all/01.png", 1080, 1920, 2);
        png(&t.0, "store/screenshots/google/phone/all/02.png", 1080, 2700, 2);
        png(&t.0, "store/screenshots/google/feature_graphic/all.png", 1024, 500, 2);
        png(&t.0, "store/screenshots/google/phone/all/03.png", 1080, 1920, 6);
        let st = load(&t.0);
        assert_eq!(st.shots_for(Shop::Apple, "iphone_6_3", "en-US").unwrap().lang, "all");
        assert_eq!(st.shots_for(Shop::Apple, "iphone_6_3", "pt-BR").unwrap().lang, "pt-BR");
        let v = validate(&t.0, &st, &Known::default());
        assert!(find(&v, "store_shot_alpha", "pt-BR/01.png").is_some(), "Apple takes no alpha");
        assert!(find(&v, "store_shot_alpha", "phone/all/03.png").is_some(), "no final store image has alpha");
        assert!(find(&v, "store_shot_alpha", "phone/all/01.png").is_none());
        assert!(find(&v, "store_shot_size", "iphone_6_9/all/01.png").is_some_and(|i| i.message.contains("1320 x 2868")));
        assert!(find(&v, "store_shot_size", "phone/all/02.png").is_some_and(|i| i.message.contains("2.3")), "1080 x 2700 is more than 2.3:1");
        assert!(find(&v, "store_shot_size", "phone/all/01.png").is_none());
        assert!(find(&v, "store_shot_count", "phone").is_none(), "2 phone shots are enough");
        assert!(find(&v, "store_shot_count", "ipad_13").is_none(), "no iPad: not required");
        w(&t.0, "store/store.json", json!({"stores": ["apple"], "apple": {"ipad": true}}));
        assert!(find(&validate(&t.0, &load(&t.0), &Known::default()), "store_shot_count", "ipad_13").is_some());
    }

    #[test]
    fn forms_missing_answers_are_errors() {
        let t = tmp("forms");
        w(&t.0, "store/store.json", json!({"stores": ["apple", "google"]}));
        let mut freq = serde_json::Map::new();
        for q in AGE_FREQUENCY.iter().skip(1) { freq.insert(q.to_string(), json!("NONE")); }
        let yes: serde_json::Map<String, Value> = AGE_YES_NO.iter().map(|q| (q.to_string(), json!(false))).collect();
        w(&t.0, "store/forms/age_rating.json", json!({"checked_on": "2026-12-18", "answered_by": "user", "frequency": freq, "yes_no": yes, "kids_age_band": null, "age_rating_override": "NONE"}));
        w(&t.0, "store/forms/export_compliance.json", json!({"checked_on": "2026-12-18", "answered_by": "user", "uses_encryption": true, "exempt": false}));
        w(&t.0, "store/forms/review.json", json!({"checked_on": "2026-12-18", "answered_by": "user", "contact_first_name": "Ana", "contact_last_name": "Lima", "contact_email": "ana@x.co", "contact_phone": "11 9999", "demo_account_required": true, "demo_account_name": "tester"}));
        w(&t.0, "store/forms/ads.json", json!({"checked_on": "2026-12-18", "answered_by": "ai", "contains_ads": true}));
        w(&t.0, "store/forms/privacy.json", json!({"checked_on": "2026-12-18", "answered_by": "user", "collects_data": true, "items": [{"data_type": "crash_logs", "purposes": ["app_functionality"], "linked_to_user": false, "tracking": false}]}));
        let csv = "Question ID (machine readable),Response (machine readable),Response value,Answer requirement,Human-friendly question label\n\
            PSL_DATA_TYPES_PERSONAL,PSL_NAME,,REQUIRED,Personal info / Name\n\
            PSL_DATA_USAGE_RESPONSES:PSL_NAME:DATA_USAGE_USER_CONTROL,PSL_DATA_USAGE_USER_CONTROL_OPTIONAL,TRUE,SINGLE_CHOICE,\"Users can choose, or not\"\n\
            PSL_DATA_USAGE_RESPONSES:PSL_NAME:DATA_USAGE_USER_CONTROL,PSL_DATA_USAGE_USER_CONTROL_REQUIRED,TRUE,SINGLE_CHOICE,Data collection is required\n";
        let mut ds = DataSafety::from_csv(csv).unwrap();
        assert_eq!(ds.rows[1].label, "Users can choose, or not");
        assert_eq!(DataSafety::from_csv(&ds.to_csv()).unwrap(), ds, "the CSV goes back as it came");
        ds.answered = Answered { checked_on: "2026-12-18".into(), answered_by: "user".into(), done_on_site: String::new() };
        w(&t.0, "store/forms/data_safety.json", serde_json::to_value(&ds).unwrap());
        let st = load(&t.0);
        assert!(st.broken.is_empty(), "{:?}", st.broken);
        let v = validate(&t.0, &st, &Known::default());
        assert!(find(&v, "store_form_unanswered", "age_rating.frequency.alcoholTobaccoOrDrugUseOrReferences").is_some());
        assert!(find(&v, "store_form_unanswered", "age_rating.yes_no").is_none());
        assert!(find(&v, "store_form_unanswered", "export_compliance.declaration").is_some(), "not exempt needs the declaration");
        assert_eq!(st.forms.export_compliance.as_ref().unwrap().uses_non_exempt(), Some(true));
        assert!(find(&v, "store_bad_phone", "review.contact_phone").is_some());
        assert!(find(&v, "store_form_unanswered", "review.demo_account_password_credential").is_some());
        assert!(find(&v, "store_form_unanswered", "store/forms/ads.json").is_some(), "only the user answers");
        assert!(find(&v, "store_form_unanswered", "ads.tracking").is_some());
        assert!(find(&v, "store_form_unanswered", "privacy.items[0].optional").is_some());
        assert!(find(&v, "store_form_unanswered", "data_safety.rows[0]").is_some());
        assert!(v.iter().any(|i| i.code == "store_bad_value" && i.message.contains("takes one answer; 2 are TRUE")));
        // A password pasted in the review form is refused (the form only takes a credential name).
        w(&t.0, "store/forms/review.json", json!({"demo_account_password": "hunter2"}));
        let st = load(&t.0);
        assert!(st.broken.iter().any(|(f, e)| f.ends_with("review.json") && e.contains("demo_account_password")));
        assert!(!serde_json::to_string(&validate(&t.0, &st, &Known::default())).unwrap().contains("hunter2"), "the secret never comes back");
    }

    #[test]
    fn site_steps_and_checklist() {
        let t = tmp("steps");
        w(&t.0, "store/store.json", json!({"category": {"google": "Puzzle"}}));
        let st = load(&t.0);
        let s = site_steps(&st);
        assert!(s.iter().any(|x| x.id == "google:category" && x.what.contains("Puzzle")));
        assert!(s.iter().any(|x| x.id == "apple:app_privacy"));
        assert_eq!(apple_privacy_checklist(&Privacy { collects_data: Some(false), ..Default::default() }).len(), 1);
        let made = init(&t.0).unwrap();
        assert!(made.iter().any(|p| p.ends_with("forms/age_rating.json")) && !made.iter().any(|p| p.ends_with("store.json")), "store.json already existed");
    }

    #[test]
    fn video_header() {
        let t = tmp("video");
        // ftyp + moov(mvhd v0: timescale 1000, duration 20000; trak/tkhd with 886 x 1920).
        let bx = |kind: &[u8], body: Vec<u8>| { let mut b = ((body.len() + 8) as u32).to_be_bytes().to_vec(); b.extend(kind); b.extend(body); b };
        let mut mvhd = vec![0u8; 4]; mvhd.extend([0; 8]); mvhd.extend(1000u32.to_be_bytes()); mvhd.extend(20000u32.to_be_bytes()); mvhd.extend([0; 80]);
        let mut tkhd = vec![0u8; 76]; tkhd.extend((886u32 << 16).to_be_bytes()); tkhd.extend((1920u32 << 16).to_be_bytes());
        let moov = bx(b"moov", [bx(b"mvhd", mvhd), bx(b"trak", bx(b"tkhd", tkhd))].concat());
        let file = [bx(b"ftyp", b"isom".to_vec()), moov].concat();
        let p = t.0.join("store/preview/apple/iphone/all.mp4");
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, file).unwrap();
        assert_eq!(video_info(&p), Some(VideoInfo { seconds: 20.0, width: 886, height: 1920 }));
        let st = load(&t.0);
        assert!(!validate(&t.0, &st, &Known::default()).iter().any(|i| i.code == "store_preview"));
    }
}
