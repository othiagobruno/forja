# Choosing store keywords (ASO)

For the AI and for game makers. Used by the `forja-store` skill (Caio) and the Publish screen. The hard limits and
the store rules live in [`STORE_RULES.md`](../STORE_RULES.md); this guide is about choosing good words inside them.
Checked 2026-12-18.

## Where search looks
| Store | Fields that count for search | Fields that do not |
|---|---|---|
| App Store | app name (30), subtitle (30), keywords (100 bytes) | promotional text, description (Apple: promotional text "doesn't affect your app's search ranking") |
| Google Play | app name (30), short description (80), full description (4,000) | there is no keyword field |

## Steps
1. **Write down what the player does**, in the player's words: verbs and things ("merge", "farm", "race", "puzzle",
   "zombies", "idle"). Not the studio's words.
2. **Make a list of 30 to 50 candidates**: the genre, the main action, the setting, the mode ("offline", "2 player"),
   and how people describe the feeling ("relaxing", "brain"). Add common spellings and the words players type in each
   language.
3. **Remove what breaks the rules**: other games' names, brands, celebrity names, "best", "#1", "top", "free", prices,
   and words the game does not deliver. The stores remove apps for this (Apple guideline 2.3.7; Play metadata
   policy).
4. **Pick by three questions**, in this order: is it true for the game? Do players type it? Can the game stand out
   among the results? A narrow phrase that fits ("merge farm") beats a broad word that does not ("game").
5. **Place the words**:
   - **Name:** the brand plus one strong word when it reads naturally ("Brand: Merge Farm"). Never a list.
   - **Apple subtitle:** a short promise with 1 or 2 more words ("Relaxing merge puzzles").
   - **Apple keywords:** the rest, comma-separated, no spaces, **no word already in the name or subtitle**, singular
     only, no "app" or "game". Fill the 100 bytes; accents count as 2 bytes.
   - **Play short description:** one clear sentence with the 2 main phrases.
   - **Play full description:** the first 3 lines say what the game is with the main phrases; each phrase appears 2
     or 3 times in the whole text, naturally. More than that is stuffing.
6. **Each language has its own words.** Translate the meaning, then check what players in that language type. Do not
   translate keywords word by word.
7. **Change a little at a time.** Change one field per release, write down the date in `store/notes`, and compare
   downloads from search after 2 to 4 weeks. Apple's promotional text can change at any time, but it does not count
   for search.

## Example (neutral)
A relaxing puzzle game about merging garden items, "Meu Jogo" in Portuguese and "My Game" in English:

| Field | English |
|---|---|
| Name | My Game: Merge Garden |
| Subtitle (Apple) | Relaxing puzzle to grow plants |
| Keywords (Apple) | flower,plant,combine,match,cozy,calm,offline,brain,casual,decorate,bloom,seed,zen |
| Short description (Play) | Merge garden items, grow rare plants and relax with calm puzzles, even offline. |

What this example avoids: no "game", no "merge" or "garden" repeated in the keywords (already in the name), no
plural duplicates, no other games' names, no "best".

## What the AI checks before proposing
- `validate` passes (limits and warnings in `STORE_RULES.md` §1).
- Every keyword is true for the game, with no claim the game cannot prove.
- No word is repeated between the Apple name, subtitle and keywords.
- Each language was chosen for that language.
- The user approves the texts before `push`. Nothing reaches a store without approval.
