use serde::{Deserialize, Deserializer, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(transparent)]
pub struct DrawerDestination(String);

impl DrawerDestination {
    pub fn new(code: impl Into<String>) -> Self {
        Self(code.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl<'de> Deserialize<'de> for DrawerDestination {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        let code = match value.as_str() {
            "Home" | "/" => "core.home",
            "Profile" | "/profile" => "core.profile",
            "Stats" | "/stats" => "core.stats",
            "PracticeSetup" | "/practice" => "core.practice",
            "Courses" | "/courses" => "core.courses",
            "Browse" | "/browse" => "core.browse",
            "HanziStudio" | "WriteHanzi" | "RecognizeHanzi" | "/hanzi-studio"
            | "/hanzi-studio/recognize" | "/write-hanzi" | "/recognize-hanzi" => "hanzi.studio",
            "Sentences" | "/sentences" => "core.sentences",
            "Games" | "/games" => "core.games",
            "Record" | "/record" => "core.record",
            "Discover" | "/discover" => "core.discover",
            "Settings" | "/settings" => "core.settings",
            "Docs" | "/docs" => "core.docs",
            _ => &value,
        };
        Ok(Self::new(code))
    }
}
