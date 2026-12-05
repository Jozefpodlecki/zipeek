use yew_icons::IconData;
use zipeek_pedagogy::grammar::catalogue::GrammarFunction;

pub fn grammar_function_icon(function: Option<GrammarFunction>) -> IconData {
    use GrammarFunction::*;
    match function {
        Some(Ability) => IconData::LUCIDE_ZAP,
        Some(Addition) => IconData::LUCIDE_PLUS,
        Some(Assistance) => IconData::LUCIDE_HEART,
        Some(Causation | Cause) => IconData::LUCIDE_LINK,
        Some(Change) => IconData::LUCIDE_REFRESH_CW,
        Some(Comparison) => IconData::LUCIDE_SCALE,
        Some(Completion | Result) => IconData::LUCIDE_CHECK_CIRCLE,
        Some(Condition) => IconData::LUCIDE_GIT_BRANCH,
        Some(ContinuingState) => IconData::LUCIDE_PAUSE,
        Some(Contrast) => IconData::LUCIDE_ARROW_LEFT_RIGHT,
        Some(Degree) => IconData::LUCIDE_SLIDERS_HORIZONTAL,
        Some(Direction) => IconData::LUCIDE_COMPASS,
        Some(Disposal) => IconData::LUCIDE_ARROW_RIGHT,
        Some(Duration) => IconData::LUCIDE_CLOCK,
        Some(Emphasis) => IconData::LUCIDE_ASTERISK,
        Some(Existence) => IconData::LUCIDE_CIRCLE_DOT,
        Some(Experience) => IconData::LUCIDE_HISTORY,
        Some(Frequency | Repetition) => IconData::LUCIDE_REPEAT,
        Some(Identity) => IconData::LUCIDE_EQUAL,
        Some(Intention | Purpose) => IconData::LUCIDE_TARGET,
        Some(Interrogative) => IconData::LUCIDE_HELP_CIRCLE,
        Some(Location) => IconData::LUCIDE_MAP_PIN,
        Some(Modification | Nominalization) => IconData::LUCIDE_PUZZLE,
        Some(Negation) => IconData::LUCIDE_X,
        Some(Obligation) => IconData::LUCIDE_CLIPBOARD_CHECK,
        Some(OngoingAction) => IconData::LUCIDE_ACTIVITY,
        Some(Passive) => IconData::LUCIDE_ARROW_DOWN_LEFT,
        Some(Permission) => IconData::LUCIDE_SHIELD_CHECK,
        Some(Possession) => IconData::LUCIDE_PACKAGE,
        Some(Quantity) => IconData::LUCIDE_HASH,
        Some(Request) => IconData::LUCIDE_MESSAGE_CIRCLE,
        Some(SentenceStructure | Sequence) => IconData::LUCIDE_LIST_ORDERED,
        Some(Simultaneity) => IconData::LUCIDE_GIT_MERGE,
        None => IconData::LUCIDE_BOOK_OPEN,
    }
}
