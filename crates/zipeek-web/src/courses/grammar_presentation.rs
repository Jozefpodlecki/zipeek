use yew_icons::IconData;
use zipeek_pedagogy::grammar::catalogue::GrammarFunction;

pub fn grammar_function_icon(function: Option<GrammarFunction>) -> IconData {
    match function {
        Some(GrammarFunction::Ability) => IconData::LUCIDE_ZAP,
        Some(GrammarFunction::Addition) => IconData::LUCIDE_PLUS,
        Some(GrammarFunction::Assistance) => IconData::LUCIDE_HEART,
        Some(GrammarFunction::Causation | GrammarFunction::Cause) => IconData::LUCIDE_LINK,
        Some(GrammarFunction::Change) => IconData::LUCIDE_REFRESH_CW,
        Some(GrammarFunction::Comparison) => IconData::LUCIDE_SCALE,
        Some(GrammarFunction::Completion | GrammarFunction::Result) => {
            IconData::LUCIDE_CHECK_CIRCLE
        }
        Some(GrammarFunction::Condition) => IconData::LUCIDE_GIT_BRANCH,
        Some(GrammarFunction::ContinuingState) => IconData::LUCIDE_PAUSE,
        Some(GrammarFunction::Contrast) => IconData::LUCIDE_ARROW_LEFT_RIGHT,
        Some(GrammarFunction::Degree) => IconData::LUCIDE_SLIDERS_HORIZONTAL,
        Some(GrammarFunction::Direction) => IconData::LUCIDE_COMPASS,
        Some(GrammarFunction::Disposal) => IconData::LUCIDE_ARROW_RIGHT,
        Some(GrammarFunction::Duration) => IconData::LUCIDE_CLOCK,
        Some(GrammarFunction::Emphasis) => IconData::LUCIDE_ASTERISK,
        Some(GrammarFunction::Existence) => IconData::LUCIDE_CIRCLE_DOT,
        Some(GrammarFunction::Experience) => IconData::LUCIDE_HISTORY,
        Some(GrammarFunction::Frequency | GrammarFunction::Repetition) => IconData::LUCIDE_REPEAT,
        Some(GrammarFunction::Identity) => IconData::LUCIDE_EQUAL,
        Some(GrammarFunction::Intention | GrammarFunction::Purpose) => IconData::LUCIDE_TARGET,
        Some(GrammarFunction::Interrogative) => IconData::LUCIDE_HELP_CIRCLE,
        Some(GrammarFunction::Location) => IconData::LUCIDE_MAP_PIN,
        Some(GrammarFunction::Modification | GrammarFunction::Nominalization) => {
            IconData::LUCIDE_PUZZLE
        }
        Some(GrammarFunction::Negation) => IconData::LUCIDE_X,
        Some(GrammarFunction::Obligation) => IconData::LUCIDE_CLIPBOARD_CHECK,
        Some(GrammarFunction::OngoingAction) => IconData::LUCIDE_ACTIVITY,
        Some(GrammarFunction::Passive) => IconData::LUCIDE_ARROW_DOWN_LEFT,
        Some(GrammarFunction::Permission) => IconData::LUCIDE_SHIELD_CHECK,
        Some(GrammarFunction::Possession) => IconData::LUCIDE_PACKAGE,
        Some(GrammarFunction::Quantity) => IconData::LUCIDE_HASH,
        Some(GrammarFunction::Request) => IconData::LUCIDE_MESSAGE_CIRCLE,
        Some(GrammarFunction::SentenceStructure | GrammarFunction::Sequence) => {
            IconData::LUCIDE_LIST_ORDERED
        }
        Some(GrammarFunction::Simultaneity) => IconData::LUCIDE_GIT_MERGE,
        None => IconData::LUCIDE_BOOK_OPEN,
    }
}
