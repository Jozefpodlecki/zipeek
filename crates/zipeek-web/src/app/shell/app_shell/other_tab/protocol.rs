use super::identity::TabId;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TabMessage {
    Hello(TabId),
    Alive(TabId),
    Goodbye(TabId),
}

impl TabMessage {
    pub(super) fn encode(self) -> String {
        match self {
            Self::Hello(id) => format!("hello:{id}"),
            Self::Alive(id) => format!("alive:{id}"),
            Self::Goodbye(id) => format!("bye:{id}"),
        }
    }

    pub(super) fn decode(value: &str) -> Option<Self> {
        let (kind, value) = value.split_once(':')?;
        let id = TabId::parse(value)?;
        match kind {
            "hello" => Some(Self::Hello(id)),
            "alive" => Some(Self::Alive(id)),
            "bye" => Some(Self::Goodbye(id)),
            _ => None,
        }
    }

    pub(super) fn sender(self) -> TabId {
        match self {
            Self::Hello(id) | Self::Alive(id) | Self::Goodbye(id) => id,
        }
    }
}

