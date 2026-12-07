# Icon Pairs review inputs

These user-supplied CSVs and the earlier implementation prompt are reference inputs only. All vendor icons are registered; the user subsequently approved incremental semantic mapping passes instead of the earlier +3,000 mapped-icon task. The CSVs are proposals, not approved mappings. The original duplicate/rejection review ledger is not included in the baseline; preserve it locally and reconcile it when available. The Rust catalogue is authoritative for active associations. In `src/icon_pairs/catalogue/unmapped/`, each placeholder has a stable key and an empty word slice. Review artwork, CC-CEDICT reading and spelling, gloss, association kind and confusion exclusions before replacing an empty slice or moving an entry to a semantic domain; never create a second entry for its constant or key. Preserve ordering of existing mapped entries. Brands and previously rejected/duplicate icons stay empty unless separately approved. No vendor artwork is copied into these review inputs.

The first general pass is recorded in `general-mapping-pass-01.csv` (accepted) and `general-mapping-pass-01-deferred.csv`. These are incremental editorial decisions, not a reconstructed historical review ledger.

The second general pass is recorded in `general-mapping-pass-02.csv` (66 accepted new spellings) and `general-mapping-pass-02-deferred.csv` (63 deferred candidate associations). These records include artwork/sense deferrals and spelling/reading or already-mapped exclusions, not a reconstructed vendor-wide ledger. Four empty entries were activated and moved into semantic domains.

The third general pass is recorded in `general-mapping-pass-03.csv` (50 accepted) and `general-mapping-pass-03-deferred.csv` (91 deferred proposals). Eight empty entries were activated and moved into semantic domains; 42 mappings extend existing representatives.

General pass 04: `general-mapping-pass-04.csv` (24 accepted) and `general-mapping-pass-04-deferred.csv` (67 deferred or redirected proposals). Two icons activated, 22 existing representatives extended.

General pass 04: `general-mapping-pass-04.csv` (24 accepted) and `general-mapping-pass-04-deferred.csv` (67 deferred or redirected proposals). Two icons activated, 22 existing representatives extended.

General pass 05 adds 70 distinct dictionary-attested spellings (46 direct, 24 conceptual), activates 3 previously empty icons and extends 67 existing representatives. 29 specific deferred decisions and 5 confusion groups are recorded. Actual vendor contact sheets reviewed; 240 full, direct-only and pass-only analogue boards passed. No runtime eligibility or compiler verification. See `general-mapping-pass-05.csv` and `general-mapping-pass-05-deferred.csv`.

Pass 06 activates 158 previously empty icons, adds 17 distinct spellings and 158 associations (133 direct, 25 conceptual). 21 candidates deferred; 404 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-06.csv` and `general-mapping-pass-06-deferred.csv`.

Pass 07 activates 91 previously empty icons, adds 1 distinct spellings and 91 associations (86 direct, 5 conceptual). 59 candidates deferred; 342 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-07.csv` and `general-mapping-pass-07-deferred.csv`.

Pass 08 activates 40 previously empty icons, adds 6 distinct spellings and 40 associations (22 direct, 18 conceptual). 71 candidates deferred; 144 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-08.csv` and `general-mapping-pass-08-deferred.csv`.

Pass 09 activates 36 previously empty icons, adds 10 distinct spellings and 36 associations (11 direct, 25 conceptual). 44 candidates deferred; 163 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-09.csv` and `general-mapping-pass-09-deferred.csv`.

Pass 10 activates 39 previously empty icons, adds 11 distinct spellings and 39 associations (17 direct, 22 conceptual). 34 candidates deferred; 241 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-10.csv` and `general-mapping-pass-10-deferred.csv`.

Pass 11 activates 38 previously empty icons, adds 2 distinct spellings and 38 associations (27 direct, 11 conceptual). 18 candidates deferred; 169 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-11.csv` and `general-mapping-pass-11-deferred.csv`.

Pass 12 activates 24 previously empty icons, adds 1 distinct spellings and 24 associations (16 direct, 8 conceptual). 35 candidates deferred; 196 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-12.csv` and `general-mapping-pass-12-deferred.csv`.

Pass 13 activates 20 previously empty icons, adds 7 distinct spellings and 20 associations (7 direct, 13 conceptual). 25 candidates deferred; 89 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-13.csv` and `general-mapping-pass-13-deferred.csv`.

Pass 14 activates 34 previously empty icons, adds 5 distinct spellings and 34 associations (19 direct, 15 conceptual). 23 candidates deferred; 199 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-14.csv` and `general-mapping-pass-14-deferred.csv`.

Pass 15 activates 23 previously empty icons, adds 4 distinct spellings and 23 associations (13 direct, 10 conceptual). 34 candidates deferred; 68 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-15.csv` and `general-mapping-pass-15-deferred.csv`.

Pass 16 activates 29 previously empty icons, adds 4 distinct spellings and 29 associations (13 direct, 16 conceptual). 25 candidates deferred; 172 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-16.csv` and `general-mapping-pass-16-deferred.csv`.

Pass 17 activates 18 previously empty icons, adds 1 distinct spellings and 18 associations (11 direct, 7 conceptual). 25 candidates deferred; 113 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-17.csv` and `general-mapping-pass-17-deferred.csv`.

Pass 18 activates 28 previously empty icons, adds 2 distinct spellings and 28 associations (17 direct, 11 conceptual). 22 candidates deferred; 172 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-18.csv` and `general-mapping-pass-18-deferred.csv`.

Pass 19 activates 26 previously empty icons, adds 0 distinct spellings and 26 associations (22 direct, 4 conceptual). 24 candidates deferred; 275 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-19.csv` and `general-mapping-pass-19-deferred.csv`.

Pass 20 activates 28 previously empty icons, adds 2 distinct spellings and 28 associations (20 direct, 8 conceptual). 21 candidates deferred; 222 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-20.csv` and `general-mapping-pass-20-deferred.csv`.

Pass 21 activates 20 previously empty icons, adds 3 distinct spellings and 20 associations (2 direct, 18 conceptual). 41 candidates deferred; 110 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-21.csv` and `general-mapping-pass-21-deferred.csv`.

Pass 22 activates 26 previously empty icons, adds 5 distinct spellings and 26 associations (13 direct, 13 conceptual). 24 candidates deferred; 259 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-22.csv` and `general-mapping-pass-22-deferred.csv`.

Pass 23 activates 26 previously empty icons, adds 8 distinct spellings and 26 associations (10 direct, 16 conceptual). 24 candidates deferred; 140 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-23.csv` and `general-mapping-pass-23-deferred.csv`.

Pass 24 activates 16 previously empty icons, adds 8 distinct spellings and 16 associations (5 direct, 11 conceptual). 34 candidates deferred; 62 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-24.csv` and `general-mapping-pass-24-deferred.csv`.

Pass 25 activates 18 previously empty icons, adds 3 distinct spellings and 18 associations (6 direct, 12 conceptual). 38 candidates deferred; 396 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-25.csv` and `general-mapping-pass-25-deferred.csv`.

Pass 26 activates 28 previously empty icons, adds 12 distinct spellings and 28 associations (3 direct, 25 conceptual). 16 candidates deferred; 242 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-26.csv` and `general-mapping-pass-26-deferred.csv`.

Pass 27 activates 28 previously empty icons, adds 7 distinct spellings and 28 associations (6 direct, 22 conceptual). 22 candidates deferred; 440 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-27.csv` and `general-mapping-pass-27-deferred.csv`.

Pass 28 activates 5 previously empty icons, adds 2 distinct spellings and 5 associations (1 direct, 4 conceptual). 37 candidates deferred; 165 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-28.csv` and `general-mapping-pass-28-deferred.csv`.

Pass 29 activates 32 previously empty icons, adds 10 distinct spellings and 32 associations (3 direct, 29 conceptual). 10 candidates deferred; 808 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-29.csv` and `general-mapping-pass-29-deferred.csv`.

Pass 30 activates 28 previously empty icons, adds 10 distinct spellings and 28 associations (6 direct, 22 conceptual). 12 candidates deferred; 1057 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-30.csv` and `general-mapping-pass-30-deferred.csv`.

Pass 31 activates 30 previously empty icons, adds 5 distinct spellings and 30 associations (18 direct, 12 conceptual). 16 candidates deferred; 452 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-31.csv` and `general-mapping-pass-31-deferred.csv`.

Pass 32 activates 30 previously empty icons, adds 9 distinct spellings and 30 associations (11 direct, 19 conceptual). 18 candidates deferred; 741 explicit confusion pairs added. Alternative depictions are tracked separately from vocabulary growth. Static registry and dictionary-reading checks only. See `general-mapping-pass-32.csv` and `general-mapping-pass-32-deferred.csv`.
