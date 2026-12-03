# Current state

The curated lexical pipeline is implemented: JSONL to Protobuf to normalized DuckDB. The user has successfully run the native compiler, the full pinned Hanzi Writer test, and a 50-entry database generation with artifact snapshot and read-only reopen verification. That evidence does not establish browser acceptance or successful compilation of subsequent editorial batches.

## Editorial checkpoint

| Property | Value |
| --- | --- |
| Current batch | `002.jsonl` (`001.jsonl` complete) |
| Entries | 1544 total; 544 / 1,000 in `002.jsonl` |
| Senses | 2134 |
| Reviewed | 1472 |
| Pending | 72 |
| Next entry ID | 1545 |
| Next sense ID | 2135 |
| First unaccounted CC-CEDICT ordinal | 1582 (上元节) |
| First pending CC-CEDICT ordinal | 124 |
| Remaining batch capacity | 456 in `002.jsonl` |
| Category coverage | 1379 / 2134 senses (64.62%); 306 categories represented |
| POS coverage | 2025 / 2134 senses (94.89%); 109 absent |
| Entries with / without categories | 1141 / 403; 382 reviewed entries without categories |

The completed classification backfill is accepted as the editorial baseline. Sequential acquisition accounts for CC-CEDICT through record 1581; 303 further records are reconciled as primary or alternate forms. The compiler audit determines their exact identities. Entries 1 through 1544 and senses 1 through 2134 have undergone individual semantic and POS assessment (unresolved cases remain pending). The first batch is full; continue appending to `002.jsonl` at the first unaccounted record. IDs remain global across batch files. There are 685 uncategorized senses in reviewed entries and 70 in pending entries. Empty fields may reflect justified absence or taxonomy gaps; the protocol does not encode a separate per-sense review flag.

Eight known classification/sense-correspondence cases remain unresolved: senses 303, 518, 562, 591, 593, 595, 652 and 778. Entry 323 (香) is now pending for perfume/spice sense division; the other cases retain their prior pending status. Do not force a specialist category onto lateralization or the uncertain historical iron term, or propagate a compound's categories/POS to its opaque components. Other pending reading, OCR, HSK and source questions remain open.

Entry 537 (一块) is pending because the sources do not resolve the scope of its 一块儿 variant across all senses. The form's supported adverbial/locative senses 887 and 888 carry HSK3 level 1; no HSK level was propagated to the quantity, aspect or currency senses. Existing 一口气儿 and 一大早儿 variant references do not independently supply HSK membership.

Taxonomy gaps for later review: ordinary cleanliness and disorder states (872, 879, 880, 889, 890), everyday fire manifestations (878), and nonspecialist social prominence (862, 903). These known meanings remain uncategorized; do not substitute household cleaning, scientific physics, occupations or media merely because those domains sometimes supply their context. Generic quantities and function words can also have justified category absence without implying a taxonomy gap. The taxonomy has not changed.

The previous Codex increment reported that compiler validation, five source checksum/count checks, audit, WIP compilation, byte-identical export/recompile and 20 compiler/protocol tests passed. Docs catalogue/search regeneration and changed-document link checks passed. The previous broader formatting, dependency Clippy and asset preflight failures remain outstanding: Practice exercise-settings whitespace, the protocol's collapsible conditional, and `dragon.webp` orientation. No Rust code, dependency, taxonomy or application UI changes accompany this lexical increment; browser and DuckDB acceptance remain separate work.

Follow [manual editorial workflow](../dictionary-data/editorial-workflow.md). Pending entries include previous unresolved readings/OCR and 得 (dé), where rare lexical senses and reading-specific HSK evidence require further review. Additional pending readings and usages include 个 (ge3), 尿 (sui1), 㠇, 颿 and 西 (Xi1); review their reading-specific HSK membership or historical usage. Further pending decisions concern 据 (ju1), 敦, 栗, 㱾, 韶, 㲋, 场 (chang2), 雨 (yu4), 㳇, 㵐水 and 㶸. Additional pending entries: 㻬, 璇, 只 (zhi1), and 䃎. New pending entries include 筲, 糊 (hu2, hu4), 膻, 芞, 䕭 (xian2), and 螉䗥. Additional pending entries include 组, 䠀, 趟, 䢺, 醯, 肆 and 魌. New pending decisions concern 驮 (tuo2 and duo4) and 鹮. 一下/一下儿 remains pending because the HSK source describes the variant differently from CC-CEDICT. 一侧化 remains pending because the source does not specify its specialist domain. Source redistribution rights remain unresolved for the idiom and historical classification inputs.

Entry 582 (一家) is pending for the precise scope of its group/organization sense. Generic set membership, certainty, and nonspecialist prominence remain examples of meanings for which a specific category may not apply. 一字儿 and 一字不落 are represented as variants. Pattern 436 is linked only to the conviction sense of 一定. Native validation and Docs asset regeneration for this increment were not run (Cargo unavailable); source checksums/counts and static identity/reference checks passed.

一对儿 is attached as a variant of 一对. Generic pair quantities, smooth progress, personal prowess and rivalry remain examples without a precise category. The figurative meanings of 一山不容二虎 and 一帆风顺 are not assigned animal, geography or maritime categories based on their literal imagery. Native compiler validation and Docs asset regeneration remain unexecuted for this increment.

一朝被蛇咬，十年怕井绳 is canonical (record 663) with 一年被蛇咬，十年怕井绳 attached as a variant; 一相情愿, 一式两份, 一往直前 and 一扫而光 are likewise attached to their corresponding canonical expressions. 第一把手 is a full form restricted to the leadership sense of 一把手, without independently asserted HSK membership. 一径 remains pending for the scope of the source gloss straightaway. Generic proficiency, completeness and change-of-course senses lack precise categories. No taxonomy changes were made. Native compiler validation and Docs asset regeneration remain unexecuted for this increment.

一时半晌 and 一时半霎 are variants of 一时半刻; 一时半会儿 is attached to 一时半会. 一暴十寒 is a variant of 一曝十寒. 一会 and 一会儿 retain their separate source-backed senses pending review of the alternating construction and variant-specific HSK scope. Generic failure, value judgments and progress lack specific semantic categories. Native compiler validation and Docs asset regeneration remain unexecuted.

一根绳上的蚂蚱, 一条道走到黑, 一槌定音, 一次方程式 and 一步一趋 are attached as forms of their corresponding canonical entries. 一模一样 preserves its alternative reading. Generic equality, quantities and ordinary progress lack precise categories. Native compiler validation and Docs asset regeneration remain unexecuted.

Chemical compounds 一氧化二氮, 一氧化氮 and 一氧化碳 are classified by substance. 一波三折 distinguishes calligraphic, narrative and figurative senses. Record 721 was already reconciled in entry 465. Generic success and failure remain without precise categories. Native compiler validation remains unexecuted.

一目瞭然 is a traditional orthographic variant of 一目了然, with both HSK memberships supported for both forms. 一相情愿 (record 756) was already reconciled. 一直 has separate spatial and temporal senses; patterns 393 and 403 apply to the temporal sense. 一眼 links to pattern 312. Ordinary looking, generic quality, cooperation and success lack precise categories. Native compiler validation and Docs asset regeneration were not run.

一笔抹煞 is a variant of 一笔抹杀; 一颗老鼠屎坏了一锅粥 is a variant of 一粒老鼠屎坏了一锅粥. 第一声 is the full form of 一声. 一丝不挂 preserves historical Buddhist nonattachment and ordinary nakedness separately. 一箩筐 remains pending for the source’s degree-adverb gloss, and 一级士官 for rank-system equivalence. 一线 records the HSK3 source’s restriction to the front-line sense. 一致性效应 is pending for its unspecified specialist domain, and 一号 for the toilet gloss’s scope. 一举两得 links to 一箭双雕 as a source-supported synonym. 满盘皆输 is a shortened form of 一着不慎，满盘皆输. Generic quality ranks, prizes, and quantity expressions lack precise category/POS coverage; no unrelated domains were forced. Native compiler validation and Docs asset regeneration were not run.

一览无遗 is a variant of 一览无余 restricted to the visual senses; 一语破的 is attached to 一语中的, 一路货 to 一路货色, and 一蹴可几, 一蹴而得 and 一蹴而成 to 一蹴而就. 一亲芳泽 is pending for the precise scope of its intimate or romantic usage. 一起 links pattern 649 to its joint-action sense; its counting sense is not attested in the pinned HSK record. Generic success/failure, visual actions and individual poverty remain uncategorized where the taxonomy does not cover them. The proverb records for 一诺千金 and 一路顺风 are corroborated by the dictionary and idiom sources. Native compiler validation and Docs asset regeneration were not run.

一灵真性 remains pending for its precise religious or philosophical meaning. 一退六二五 is reconciled as a variant of entry 659; 一锤定音 (entry 727) now includes corroborating idiom evidence. 一锅端 is a variant of 连锅端, 一头热 is an abbreviation of 剃头挑子一头热, and 一面之辞 is an idiom-source variant of 一面之词. Grammar patterns 52 and 155 apply to the simultaneous-action sense of 一边; pattern 317 to 一遍 and 204 to 一阵子. No taxonomy changes. Native compiler validation and Docs asset regeneration remain unexecuted.

The `002.jsonl` editorial checkpoint has two additional pending decisions: 一点 (scope of the 一点儿 form and its HSK3 membership) and 七情 (the unspecified seven-relations sense). Entry 832 includes the soup variant of the rat-droppings proverb. Exact source retrieval, checksum verification, identity allocation and serialization are assisted by an external agent-local index; linguistic decisions remain manual. The toolkit is not an application or build dependency. Static validation passed; native compiler validation and Docs asset regeneration remain unexecuted.

Current unresolved decisions added during the second batch: 上 and 下 (scope of historical variants 丄 and 丅), 三 (surname HSK scope), 三七 (botanical synonymy), 三不 (unidentified slogan), 三九天 (traditional counting-period scope), 三星 (specific Samsung corporate identity), 三归依 (refuge practice versus the Three Jewels), and 三氯氰胺 (source gloss incorrectly or ambiguously identifies melamine). All are pending with sense notes. Regional forms 七爷八爷/黑白无常 and 四号电池/七号电池 use a sense note because lexical forms do not carry region fields. 三C is a form of entry 7. The external toolkit now supports explicit reverse cross-reference retrieval and collision reports; neither makes automatic semantic decisions. Static validation passed; native validation, WIP compilation and Docs generation remain unexecuted.

Additional unresolved lexical decisions: 三田 (unidentified three qi points), 三级士官 (rank-system equivalence), 三资企业 (source translation differs from conventional foreign-investment terminology), and 三通 (unspecified three links). 三号电池 preserves distinct mainland C-size and Taiwan AA senses, with 二号电池 and 五号电池 restricted to their respective meanings. 三角 HSK evidence attests only the triangle sense; the protocol carries membership at entry/form level, so the restriction is recorded in the sense note. Static checks include new shape, form restriction and duplicate-provenance guards; native validation, WIP compilation and Docs generation remain unexecuted.

The latest lexical increment distinguishes 上 (shang3) from the existing shang4 entry, separates eight senses of 上下, links 上下铺 and 上下床 as synonyms, and consolidates 上不了台面 variants and 上元 with 元宵节. No new pending entries. Native validation and WIP compilation remain unexecuted.

## Current outstanding work

- Approved Pinyin design: retain readable numeric Pinyin strings in authored JSONL; implement a stable syllable catalogue and lossless numeric encoding in the compiled representation as a separate protocol change. Preserve mixed-script tokens, punctuation, capitalization, neutral tones, and erhua. This is not yet implemented.
- Continue the [manual editorial workflow](../dictionary-data/editorial-workflow.md), resolving pending source discrepancies, coverage and redistribution rights. Validate and compile each increment. Complete source reconciliation and verify lossless export before deleting editorial JSONL.
- Verify the desktop startup query after the literal-semicolon guard correction. Regenerate and install the dictionary containing course tables; verify Pinyin stage navigation, lessons and checks in desktop and browser.
- Complete database-backed course rendering for grammar, vocabulary and guided activity content. Grammar curriculum rows are now imported from the same pinned CSVs as the existing offline Rust projection; the Pinyin lesson pages query DuckDB directly. Written checks and guided activity banks are still compiled Rust data. Preserve lesson and pattern identities and personal progress.
- Test the current generated dictionary, Browse, full-text search, pagination and Practice under both web base paths. Practice still uses an entry-level payload; sense-specific selection remains unfinished. Do not add new SQL views without approval.
- Extend the character inventory to traditional and alternative forms. Preserve one-to-many variant relationships and eliminate lossy reading aggregation; keep character composition distinct from expression meaning.
- Hanzi Writer insertion uses the shared 2,048-row bulk limit and logs intermediate progress at DEBUG; verify native import and artifact counts. Remaining generator logging work: capture Git diagnostics and separate remote-dataset integration tests from ordinary offline tests.
- Correct native unpack deletion semantics without removing unmanaged files or personal data.
- Verify the new `zipeek-pedagogy-worker` crate, generated browser entry point, `cargo make web-dev` and relocated native web unit tests. Dictionary installation now renders the generated browser entry rather than mutating the canonical template; retry the previously failed installation and verify startup. Confirm both browser base paths and desktop startup.
- Run current native/WASM builds, relevant unit tests and Chrome E2E; verify the reducer-backed Docs explorer, ranked search, catalogue/search retry, navigation, article source/render switching, shared scroller heading links, typed document service and issue images. Verify optional local services and desktop features against their own current contracts; actual signed update, model inference and browser evidence acceptance remain separate requirements.

Specific user-reported issues remain in the [issue library](../issues/OPEN.md). This page tracks current work rather than release history. The existence of tests is not evidence of a passing run.
