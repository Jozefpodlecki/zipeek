#[path = "browse_interactions/detail.rs"]
mod detail;
#[path = "browse_interactions/metadata.rs"]
mod metadata;

use thirtyfour::{Key, WebElement};
use zipeek_e2e::page_objects;
use zipeek_e2e::page_objects::{WebDriverActions, WebElementQueryActions};

use zipeek_e2e::{Harness, HarnessResult, ScenarioContext, SuiteKind};

const FIXTURE_WORD: &str = "\u{5531}K";
const FIXTURE_ROUTE: &str = "/#/browse?query=%E5%94%B1K";

async fn open_fixture_word(ctx: &ScenarioContext) -> HarnessResult<WebElement> {
    let driver = &ctx.driver;
    ctx.open_route(FIXTURE_ROUTE.trim_start_matches("/#"))
        .await?;
    let card = page_objects::browse::word_card(driver, FIXTURE_WORD).await?;
    zipeek_e2e::e2e_ensure!(card.find_all_css("[data-browse-sense-panel]").await?.is_empty());
    Ok(card)
}

async fn browse_expanded_meanings_keep_sense_metadata_scoped(
    ctx: ScenarioContext,
) -> HarnessResult<()> {
    let card = open_fixture_word(&ctx).await?;
    let meaning = card.query_single("[data-presentation-field='meaning']").await?;
    zipeek_e2e::e2e_ensure!(meaning.text().await?.contains("to sing karaoke"));
    let id = card
        .attr("data-browse-word-id")
        .await?
        .ok_or("Missing word ID")?;
    let panel = page_objects::browse::open_meanings(&ctx.driver, &card).await?;
    zipeek_e2e::e2e_ensure!(
        ctx.driver
            .current_url()
            .await?
            .as_str()
            .contains(&format!("/browse/{id}"))
    );
    let sense = panel.query_single("[data-dictionary-sense]").await?;
    zipeek_e2e::e2e_ensure!(!sense.text().await?.trim().is_empty());
    zipeek_e2e::e2e_ensure!(
        panel
            .find_all_css("[data-meaning-navigator]")
            .await?
            .is_empty()
    );
    ctx.driver
        .query_single("[data-component='browse-detail']")
        .await?;
    ctx.driver
        .query_single("[data-component='browse-detail'] a")
        .await?
        .click()
        .await?;
    page_objects::browse::assert_word_visible(&ctx.driver, FIXTURE_WORD).await?;
    ctx.checkpoint("browse-expanded-meanings").await?;
    Ok(())
}

async fn browse_without_selected_set_links_to_word_sets(ctx: ScenarioContext) -> HarnessResult<()> {
    let card = open_fixture_word(&ctx).await?;
    zipeek_e2e::e2e_ensure!(
        card.find_all_css(page_objects::browse::SAVE_BUTTON)
            .await?
            .is_empty(),
        "Saving should not be offered without a selected Word Set"
    );
    let choose_set = card.query_single(page_objects::browse::CHOOSE_SET).await?;
    zipeek_e2e::e2e_ensure!(
        choose_set
            .attr("href")
            .await?
            .is_some_and(|href| href.contains("profile")),
        "The bookmark must navigate to Profile"
    );
    zipeek_e2e::e2e_ensure!(
        choose_set.inner_html().await?.contains("Choose a Word Set"),
        "The bookmark link must contain its accessible name"
    );
    choose_set.click().await?;
    ctx.driver
        .query_single("[data-component='profile-page']")
        .await?;
    Ok(())
}

async fn profile_word_set_lookup_round_trip(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/profile").await?;
    ctx.viewport().responsive(1280, 850, false).await?;
    page_objects::word_sets::create(driver, "Profile lookup E2E").await?;
    driver
        .query_single("[data-word-set-add-words]")
        .await?
        .click()
        .await?;
    let input = driver.query_single("[data-word-set-lookup-input]").await?;
    input.send_keys(FIXTURE_WORD).await?;
    let row = driver
        .query_first_named("[data-word-set-lookup] [role='group'][aria-label='Add from dictionary'] [role='option'][aria-disabled='false']", "Profile dictionary lookup")
        .await?;
    let id = row.attr("data-value").await?.ok_or("Missing dictionary identity")?;
    row.click().await?;
    driver.query_single("[data-word-set-count='1']").await?;
    driver.query_single(&format!("[data-word-set-lookup] [role='group'][aria-label='In this set'] [role='option'][data-value='{id}'][aria-disabled='true']")).await?;
    input.send_keys(Key::Escape).await?;
    driver
        .query_single(&format!("[data-word-set-word-id='{id}']"))
        .await?;
    driver.query_single("[data-word-set-count='1']").await?;
    driver.refresh().await?;
    driver
        .query_single(&format!("[data-word-set-word-id='{id}']"))
        .await?;
    driver
        .query_single(&format!("[data-remove-word-id='{id}']"))
        .await?
        .click()
        .await?;
    driver.query_single("[data-word-set-count='0']").await?;
    ctx.checkpoint("profile-word-set-lookup").await?;
    Ok(())
}

async fn profile_word_set_compact_navigation(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.viewport().responsive(390, 844, true).await?;
    ctx.open_route("/profile").await?;
    driver.query_single("[data-ui='collection-workspace'][data-mode='sidebar']").await?;
    page_objects::word_sets::create(driver, "Compact lookup E2E").await?;
    driver.query_with_text("[data-word-set-option]", "Compact lookup E2E").await?.click().await?;
    driver.query_single("[data-ui='collection-workspace'][data-mode='content']").await?;
    let input = driver.query_single("[data-word-set-lookup-input]").await?;
    input.send_keys(FIXTURE_WORD).await?;
    let option = driver.query_first_named("[data-word-set-lookup] [role='group'][aria-label='Add from dictionary'] [role='option'][aria-disabled='false']", "Compact dictionary lookup").await?;
    option.click().await?;
    driver.query_single("[data-word-set-count='1']").await?;
    input.send_keys(Key::Escape).await?;
    driver.query_single("[data-word-set-back]").await?.click().await?;
    driver.query_single("[data-ui='collection-workspace'][data-mode='sidebar']").await?;
    zipeek_e2e::e2e_ensure!(!page_objects::navigation::has_horizontal_overflow(driver).await?);
    ctx.checkpoint("profile-word-set-compact").await?;
    Ok(())
}

async fn browse_save_remove_persists_across_reload(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/profile").await?;
    page_objects::word_sets::create(driver, "Browse E2E").await?;
    zipeek_e2e::e2e_ensure!(
        page_objects::word_sets::selected_set_label(driver)
            .await?
            .contains("Browse E2E")
    );
    zipeek_e2e::e2e_ensure!(
        page_objects::word_sets::persisted_set_names(driver)
            .await?
            .contains(&"Browse E2E".to_owned())
    );

    let card = open_fixture_word(&ctx).await?;
    let raw_word_id = card
        .attr("data-browse-word-id")
        .await?
        .ok_or("Browse result is missing its word ID")?;
    let word_id = raw_word_id
        .parse::<i32>()
        .map_err(|error| format!("Invalid Browse word ID {raw_word_id:?}: {error}"))?;
    let save = page_objects::browse::save_button(&card).await?;
    zipeek_e2e::e2e_ensure_eq!(
        save.attr("aria-label").await?.as_deref(),
        Some("Add to Word Set")
    );
    save.click().await?;
    card.query_single(page_objects::browse::SAVE_ACTIVE).await?;

    driver.refresh().await?;
    page_objects::browse::assert_word_visible(driver, FIXTURE_WORD).await?;
    let saved = driver
        .query_single(page_objects::browse::SAVE_ACTIVE)
        .await?;
    zipeek_e2e::e2e_ensure_eq!(
        saved.attr("aria-label").await?.as_deref(),
        Some("Remove from Word Set")
    );
    let sets = page_objects::browser::saved_word_sets(driver).await?;
    zipeek_e2e::e2e_ensure!(
        sets.iter().any(|set| {
            set["name"] == "Browse E2E"
                && set["word_ids"]
                    .as_array()
                    .is_some_and(|ids| ids.iter().any(|id| id.as_i64() == Some(i64::from(word_id))))
        }),
        "Saved Word Set must contain the selected dictionary word"
    );

    saved.click().await?;
    driver
        .query_single(page_objects::browse::SAVE_INACTIVE)
        .await?;
    let sets = page_objects::browser::saved_word_sets(driver).await?;
    zipeek_e2e::e2e_ensure!(
        sets.iter().all(|set| {
            set["word_ids"]
                .as_array()
                .is_some_and(|ids| ids.iter().all(|id| id.as_i64() != Some(i64::from(word_id))))
        }),
        "Removing a word must update persisted Word Set membership"
    );
    driver.refresh().await?;
    page_objects::browse::assert_word_visible(driver, FIXTURE_WORD).await?;
    driver
        .query_single(page_objects::browse::SAVE_INACTIVE)
        .await?;
    let restored = page_objects::browser::saved_word_sets(driver).await?;
    zipeek_e2e::e2e_ensure!(
        restored.iter().all(|set| {
            set["word_ids"]
                .as_array()
                .is_some_and(|ids| ids.iter().all(|id| id.as_i64() != Some(i64::from(word_id))))
        }),
        "Removed dictionary word reappeared in a Word Set after reload"
    );
    ctx.checkpoint("browse-word-set-round-trip").await?;
    Ok(())
}

async fn browse_audio_is_accessible(ctx: ScenarioContext) -> HarnessResult<()> {
    let card = open_fixture_word(&ctx).await?;
    let listen = card.query_single(page_objects::browse::LISTEN).await?;
    zipeek_e2e::e2e_ensure!(listen.is_displayed().await?);
    zipeek_e2e::e2e_ensure!(listen.is_enabled().await?);
    zipeek_e2e::e2e_ensure_eq!(listen.attr("aria-label").await?.as_deref(), Some("Listen"));
    zipeek_e2e::e2e_ensure_eq!(listen.tag_name().await?, "button");
    Ok(())
}

async fn browse_empty_results_are_not_errors(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/browse?query=zzzipeeknonexistentxx9999999")
        .await?;
    let status = driver.query_single(page_objects::browse::EMPTY).await?;
    zipeek_e2e::e2e_ensure!(status.text().await?.contains("No matches"));
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css("[data-component='browse-pagination']")
            .await?
            .is_empty(),
        "Empty results must not display zero-page pagination"
    );
    page_objects::browse::assert_healthy(driver).await?;
    zipeek_e2e::e2e_ensure!(
        driver
            .find_all_css(page_objects::browse::WORD_CARD)
            .await?
            .is_empty()
    );
    Ok(())
}

async fn browse_pagination_returns_to_first_page(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/browse").await?;
    page_objects::browse::ready(driver).await?;
    page_objects::browse::assert_healthy(driver).await?;
    page_objects::browse::wait_for_page(driver, 1).await?;
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../../zipeek-web/static/hanzi.manifest.json"))
            .map_err(|error| format!("Invalid dictionary manifest: {error}"))?;
    let rows = manifest["rows"]
        .as_u64()
        .ok_or("Missing dictionary row count")?;
    let expected = format!("1 / {}", rows.div_ceil(5));
    let pagination = driver.query_single(page_objects::browse::PAGE).await?;
    zipeek_e2e::e2e_ensure_eq!(pagination.text().await?, expected);
    let first_page_ids = page_objects::browse::visible_word_ids(driver).await?;
    zipeek_e2e::e2e_ensure_eq!(
        first_page_ids.len(),
        5,
        "The first page must contain five distinct dictionary entries"
    );
    let next = driver.query_single(page_objects::browse::NEXT).await?;
    zipeek_e2e::e2e_ensure!(
        next.is_enabled().await?,
        "The expanded dictionary must have a second page"
    );
    next.click().await?;
    page_objects::browse::wait_for_page(driver, 2).await?;
    let second_page_ids = page_objects::browse::visible_word_ids(driver).await?;
    zipeek_e2e::e2e_ensure_eq!(
        second_page_ids.len(),
        5,
        "The second page must contain five dictionary entries"
    );
    zipeek_e2e::e2e_ensure!(
        first_page_ids
            .iter()
            .all(|id| !second_page_ids.contains(id)),
        "Dictionary pagination repeated entries across pages: first={first_page_ids:?}, second={second_page_ids:?}"
    );
    let previous = driver.query_single(page_objects::browse::PREVIOUS).await?;
    zipeek_e2e::e2e_ensure!(previous.is_enabled().await?);
    previous.click().await?;
    page_objects::browse::wait_for_page(driver, 1).await?;
    zipeek_e2e::e2e_ensure_eq!(
        page_objects::browse::visible_word_ids(driver).await?,
        first_page_ids,
        "Returning to page one must restore the same dictionary entries in the same order"
    );
    zipeek_e2e::e2e_ensure!(
        !driver
            .find_css(page_objects::browse::PREVIOUS)
            .await?
            .is_enabled()
            .await?,
        "Previous must be disabled on the first dictionary page"
    );
    let label = driver
        .query_single(page_objects::browse::PAGE)
        .await?
        .text()
        .await?;
    let last_page = label
        .split_once(" / ")
        .ok_or("Missing page total")?
        .1
        .parse::<u32>()
        .map_err(|error| format!("Invalid page count: {error}"))?;
    driver
        .query_single("[data-browse-last]")
        .await?
        .click()
        .await?;
    page_objects::browse::wait_for_page(driver, last_page).await?;
    zipeek_e2e::e2e_ensure!(
        !driver
            .query_single(page_objects::browse::NEXT)
            .await?
            .is_enabled()
            .await?
    );
    driver
        .query_single("[data-browse-first]")
        .await?
        .click()
        .await?;
    page_objects::browse::wait_for_page(driver, 1).await?;
    zipeek_e2e::e2e_ensure_eq!(
        page_objects::browse::visible_word_ids(driver).await?,
        first_page_ids
    );
    Ok(())
}

async fn browse_live_query_round_trip(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/browse").await?;
    page_objects::browse::wait_for_search_query(driver, "", None, 5).await?;

    page_objects::browse::set_search_query(driver, FIXTURE_WORD).await?;
    let matching =
        page_objects::browse::wait_for_search_query(driver, FIXTURE_WORD, Some(FIXTURE_WORD), 1)
            .await?;
    page_objects::browse::set_search_query(driver, "").await?;
    let restored = page_objects::browse::wait_for_search_query(driver, "", None, 5).await?;
    zipeek_e2e::e2e_ensure_eq!(restored["query"].as_str(), Some(""));
    zipeek_e2e::e2e_ensure_ne!(
        restored["ids"],
        matching["ids"],
        "Clearing the search must restore the unfiltered word IDs"
    );
    ctx.checkpoint("browse-query-round-trip").await?;
    Ok(())
}

async fn word_discovery_meaning_navigation(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/discover").await?;
    driver
        .query_single("[data-lexical-filter-toggle]")
        .await?
        .click()
        .await?;
    for (name, enabled) in [
        ("images", false),
        ("audio", false),
        ("text", true),
        ("reveal", false),
        ("autoplay", false),
    ] {
        let checkbox = driver
            .query_single(format!("[data-discover-preference='{name}']"))
            .await?;
        if checkbox.is_selected().await? != enabled {
            checkbox.click().await?;
        }
    }
    driver
        .query_single("[data-lexical-filter-toggle]")
        .await?
        .click()
        .await?;
    driver.query_single("[data-discovery-mode='text']").await?;
    driver
        .query_single("[data-discover-reveal]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-discover-reveal][aria-pressed=true]")
        .await?;
    driver
        .query_single("[data-discover-reveal]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-discover-reveal][aria-pressed=false]")
        .await?;
    driver
        .query_single("[data-discover-reveal]")
        .await?
        .click()
        .await?;
    let current = driver.query_single("[data-meaning-index='1']").await?;
    let count = current
        .attr("data-meaning-count")
        .await?
        .ok_or("Missing meaning count")?
        .parse::<usize>()
        .map_err(|error| format!("Invalid meaning count: {error}"))?;
    zipeek_e2e::e2e_ensure!(count > 0);
    if count > 1 {
        let previous = driver.query_single("[data-previous-meaning]").await?;
        zipeek_e2e::e2e_ensure!(!previous.is_enabled().await?);
        let next = driver.query_single("[data-next-meaning]").await?;
        zipeek_e2e::e2e_ensure!(next.is_enabled().await?);
        next.click().await?;
        driver.query_single("[data-meaning-index='2']").await?;
        previous.click().await?;
        driver.query_single("[data-meaning-index='1']").await?;
    }
    driver
        .query_single("[data-next-random-word]")
        .await?
        .click()
        .await?;
    driver
        .query_single("[data-discover-reveal]")
        .await?
        .click()
        .await?;
    driver.query_single("[data-meaning-index='1']").await?;
    ctx.checkpoint("word-discovery-meaning-navigation").await?;
    Ok(())
}

async fn browse_filter_suggestions_are_bounded(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/browse").await?;
    page_objects::browse::ready(driver).await?;
    driver
        .query_single("[data-browse-filter-toggle]")
        .await?
        .click()
        .await?;
    driver.query_single("#browse-filter-option-0").await?;
    let options = driver
        .find_all_css("#browse-filter-suggestions [role='option']")
        .await?;
    zipeek_e2e::e2e_ensure!(!options.is_empty() && options.len() <= 10);
    let input = driver
        .query_single("[data-browse-filter-autocomplete]")
        .await?;
    input.send_keys("noun").await?;
    driver.query_single("#browse-filter-option-0").await?;
    let options = driver
        .find_all_css("#browse-filter-suggestions [role='option']")
        .await?;
    zipeek_e2e::e2e_ensure!(options.len() <= 10);
    Ok(())
}

async fn browse_pinyin_sequence_ranking(ctx: ScenarioContext) -> HarnessResult<()> {
    let driver = &ctx.driver;
    ctx.open_route("/browse?query=biao%20ge").await?;
    page_objects::browse::assert_word_visible(driver, "表哥").await?;
    page_objects::browse::assert_word_visible(driver, "表格").await?;
    for (query, headword) in [("biao3ge1", "表哥"), ("biao3ge2", "表格")] {
        ctx.open_route("/").await?;
        ctx.open_route(&format!("/browse?query={query}")).await?;
        let snapshot = page_objects::browse::wait_for_search_query(driver, query, Some(headword), 1).await?;
        zipeek_e2e::e2e_ensure_eq!(
            snapshot["headwords"].as_array().and_then(|words| words.first()).and_then(|word| word.as_str()),
            Some(headword),
            "The complete reading with explicit tones must rank first"
        );
    }
    ctx.checkpoint("browse-pinyin-sequence-ranking").await?;
    Ok(())
}

#[tokio::test]
async fn browse_interactions() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    harness
        .run(
            "browse_word_set_discovery",
            browse_without_selected_set_links_to_word_sets,
        )
        .await?;
    harness
        .run(
            "browse_word_set_membership",
            browse_save_remove_persists_across_reload,
        )
        .await?;
    harness
        .run(
            "profile_word_set_lookup",
            profile_word_set_lookup_round_trip,
        )
        .await?;
    harness.run("profile_word_set_compact_navigation", profile_word_set_compact_navigation).await?;
    harness
        .run("browse_listen_accessibility", browse_audio_is_accessible)
        .await?;
    harness
        .run("browse-pinyin-sequence-ranking", browse_pinyin_sequence_ranking)
        .await?;
    harness
        .run("browse_empty_search", browse_empty_results_are_not_errors)
        .await?;
    harness
        .run("browse_live_query_round_trip", browse_live_query_round_trip)
        .await?;
    harness
        .run(
            "browse_pagination_round_trip",
            browse_pagination_returns_to_first_page,
        )
        .await?;
    harness
        .run(
            "browse_expanded_meanings",
            browse_expanded_meanings_keep_sense_metadata_scoped,
        )
        .await?;
    harness
        .run(
            "word_discovery_meaning_navigation",
            word_discovery_meaning_navigation,
        )
        .await?;
    harness
        .run(
            "browse_filter_suggestions_bounded",
            browse_filter_suggestions_are_bounded,
        )
        .await?;
    run_metadata_cases(&mut harness).await?;
    harness.finish().await
}

async fn run_metadata_cases(harness: &mut Harness) -> HarnessResult<()> {
    harness
        .run(
            "detail_readonly_previews_and_sentences",
            detail::previews_and_sentence_navigation,
        )
        .await?;
    harness
        .run(
            "detail_grammar_and_sense_relationships",
            metadata::detail_grammar_and_sense_relationship_navigation,
        )
        .await?;
    harness
        .run(
            "catalogue_session_and_pending_coalescing",
            metadata::catalogue_survives_navigation_and_coalesces_pending_initialization,
        )
        .await?;
    harness
        .run(
            "catalogue_failure_retry",
            metadata::catalogue_failure_can_retry_without_poisoning_the_session,
        )
        .await
}

#[tokio::test]
async fn browse_metadata_pages() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Pages).await?;
    run_metadata_cases(&mut harness).await?;
    harness.finish().await
}

#[tokio::test]
async fn browse_detail_root() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Root).await?;
    harness
        .run(
            "detail_readonly_previews_and_sentences",
            detail::previews_and_sentence_navigation,
        )
        .await?;
    harness
        .run(
            "stored_examples_without_inference",
            detail::stored_examples_without_inference,
        )
        .await?;
    harness.finish().await
}

#[tokio::test]
async fn browse_detail_pages() -> HarnessResult<()> {
    let mut harness = Harness::start(SuiteKind::Pages).await?;
    harness
        .run(
            "detail_readonly_previews_and_sentences",
            detail::previews_and_sentence_navigation,
        )
        .await?;
    harness
        .run(
            "stored_examples_without_inference",
            detail::stored_examples_without_inference,
        )
        .await?;
    harness.finish().await
}
