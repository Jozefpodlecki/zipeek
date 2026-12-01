mod evidence;
mod identity;
mod persistence;

pub(crate) use zipeek_simulator::{
    ActivityDistribution, AdvanceOptions, CancellationToken, EXERCISES, GAMES,
    Scenario, ScenarioBuilder, ScenarioConfiguration, SimulatedActivity,
};
pub(crate) use persistence::{EventPersistenceError, RecordingAudit, persist_event};
pub(crate) use evidence::{encode_practice_event,encode_study_sets,session_id};
pub(crate) use identity::{CatalogueError, SimulatorCatalogue};

#[cfg(test)]
mod tests {
    use crate::route::GameId;
    use zipeek_simulator::GAMES;

    #[test]
    fn all_simulated_games_exist_in_web_routes() {
        for game in GAMES {
            assert_eq!(GameId::from_slug(game.slug()).map(GameId::slug), Some(game.slug()));
        }
    }
}


