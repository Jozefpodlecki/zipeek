use chrono::{DateTime, NaiveDate, Utc};
use zipeek_simulator::ScenarioConfiguration;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunSpecification {
    pub configuration: ScenarioConfiguration,
    pub end_at: DateTime<Utc>,
}

impl RunSpecification {
    pub fn parse(
        mut configuration: ScenarioConfiguration,
        seed: &str,
        end_date: &str,
        now: DateTime<Utc>,
    ) -> Result<Self, String> {
        if seed.is_empty() || !seed.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err("Enter a whole-number seed from 0 to 18446744073709551615.".into());
        }
        configuration.seed = seed
            .parse()
            .map_err(|_| "The seed exceeds the supported 64-bit range.")?;
        configuration
            .validate()
            .map_err(|error| error.to_string())?;
        let date = NaiveDate::parse_from_str(end_date, "%Y-%m-%d")
            .map_err(|_| "Choose a valid simulation end date.")?;
        if date >= now.date_naive() {
            return Err("Choose an end date before today (UTC).".into());
        }
        let end_at = date
            .and_hms_opt(23, 59, 0)
            .ok_or("Invalid simulation end time")?
            .and_utc();
        Ok(Self {
            configuration,
            end_at,
        })
    }
}

