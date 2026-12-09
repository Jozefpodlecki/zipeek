#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DrawerDestination {
    Home,
    Profile,
    Stats,
    PracticeSetup,
    Courses,
    Browse,
    WriteHanzi,
    RecognizeHanzi,
    Sentences,
    Games,
    Record,
    Discover,
    Settings,
    Docs,
}
