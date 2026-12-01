pub const WANTS_ABILITIES_CHECKS: [GuidedQuestion; 5] = [    GuidedQuestion { prompt: "Which says 'I want to learn Chinese'?", choices: ["我学想中文。", "我想学中文。", "我会想中文。"], correct: 1, rationale: "想 comes before the intended action 学中文." },
    GuidedQuestion { prompt: "Which asks for a glass of water directly?", choices: ["我要一杯水。", "我一杯要水。", "我是一杯水。"], correct: 0, rationale: "要 comes before the wanted noun phrase 一杯水. Politeness depends on context." },
    GuidedQuestion { prompt: "Which says she has learned to speak Chinese?", choices: ["她中文会说。", "她说会中文。", "她会说中文。"], correct: 2, rationale: "会 precedes the learned skill 说中文." },
    GuidedQuestion { prompt: "Which says 'I cannot go today'?", choices: ["我今天不能去。", "我今天去不能。", "我不今天能去。"], correct: 0, rationale: "不能 is placed before 去, after 今天." },
    GuidedQuestion { prompt: "Which asks permission to sit here?", choices: ["我坐这里可以吗在哪里？", "我可以坐这里吗？", "我这里吗可以坐？"], correct: 1, rationale: "可以 precedes 坐, and the question particle 吗 comes at the end." },];

pub const POSSESSION_QUANTITY_CHECKS: [GuidedQuestion; 5] = [    GuidedQuestion { prompt: "Which says ‘I have one book’?", choices: ["我是一本书。", "我有一本书。", "我一本有书。"], correct: 1, rationale: "有 indicates possession; 一本 classifies the book." },
    GuidedQuestion { prompt: "Which is the correct negative of ‘I have a computer’?", choices: ["我不有电脑。", "我没有电脑。", "我不是有电脑。"], correct: 1, rationale: "Use 没有 to negate possession." },
    GuidedQuestion { prompt: "Which says ‘I have three apples’?", choices: ["我有三个苹果。", "我有三本苹果。", "我三个有苹果。"], correct: 0, rationale: "三个苹果 uses the general classifier 个 with the count." },
    GuidedQuestion { prompt: "Which asks ‘How many books do you have?’", choices: ["你有几书本？", "你几本有书？", "你有几本书？"], correct: 2, rationale: "几本书 keeps 本 between the quantity question and 书." },
    GuidedQuestion { prompt: "Which asks for an unspecified number of apples?", choices: ["你有多少个苹果？", "你有多少本苹果？", "你多少有苹果个？"], correct: 0, rationale: "多少个苹果 uses an open-ended number question and a suitable classifier." },];

pub const INTRO_CHECKS: [GuidedQuestion; 4] = [    GuidedQuestion { prompt: "Which means ‘She is a teacher’?", choices: ["她是老师。", "她不老师。", "她吗老师。"], correct: 0, rationale: "是 links the subject to the noun phrase 老师." },
    GuidedQuestion { prompt: "Which means ‘I do not drink tea’?", choices: ["我喝不茶。", "我不喝茶。", "我吗喝茶。"], correct: 1, rationale: "不 precedes the verb 喝." },
    GuidedQuestion { prompt: "Which is a yes/no question?", choices: ["你喜欢咖啡不。", "你吗喜欢咖啡。", "你喜欢咖啡吗？"], correct: 2, rationale: "吗 is placed at the end of the statement." },
    GuidedQuestion { prompt: "Which has the usual subject–verb–object order?", choices: ["我学习中文。", "中文我学习。", "学习我中文。"], correct: 0, rationale: "我 is the subject, 学习 the verb, and 中文 the object." },];

pub const TIME_PLACE_CHECKS: [GuidedQuestion; 5] = [    GuidedQuestion { prompt: "Which says ‘I study Chinese today’?", choices: ["我今天学习中文。", "我学习今天中文。", "今天中文我学习。"], correct: 0, rationale: "今天 goes before the verb 学习." },
    GuidedQuestion { prompt: "Which says ‘I study at school’?", choices: ["我学习在学校。", "我在学校学习。", "我去学校学习在。"], correct: 1, rationale: "在学校 is the place where studying happens, so it precedes 学习." },
    GuidedQuestion { prompt: "Choose the usual order for ‘I study at school today’.", choices: ["我学校今天在学习。", "我学习今天在学校。", "我今天在学校学习。"], correct: 2, rationale: "Subject + time + location + action is a useful default pattern." },
    GuidedQuestion { prompt: "Which means ‘I am going to school tomorrow’?", choices: ["我明天去学校。", "我明天在学校。", "我明天学校去在。"], correct: 0, rationale: "去 expresses going to a destination; 在 describes being or acting at a place." },
    GuidedQuestion { prompt: "Which asks ‘Where do you study’?", choices: ["你学习在哪里？", "你在哪里学习？", "哪里你学习在？"], correct: 1, rationale: "For the taught pattern, 在哪里 takes the location slot before 学习." },];

pub const DESCRIPTIONS_CHECKS: [GuidedQuestion; 5] = [    GuidedQuestion { prompt: "Choose 'He is busy.'", choices: ["他是忙。", "他很忙。", "他有忙。"], correct: 1, rationale: "很忙 describes his state; an ordinary adjective predicate does not require 是." },
    GuidedQuestion { prompt: "Which describes pretty clothing?", choices: ["这件衣服很漂亮。", "这件衣服是漂亮。", "这件衣服漂亮很。"], correct: 0, rationale: "很 comes before 漂亮 in this ordinary description." },
    GuidedQuestion { prompt: "Choose 'It is not cold today.'", choices: ["今天没有冷。", "今天是冷不。", "今天不冷。"], correct: 2, rationale: "不 directly negates the adjective 冷." },
    GuidedQuestion { prompt: "Choose 'This tea is too hot.'", choices: ["这杯茶了太热。", "这杯茶太热了。", "这杯茶太了热。"], correct: 1, rationale: "太热了 frames a strong or excessive degree." },
    GuidedQuestion { prompt: "Choose 'Today is colder than yesterday.'", choices: ["今天比昨天冷。", "今天冷比昨天。", "昨天比今天冷。"], correct: 0, rationale: "今天 is the compared subject; 比昨天 precedes 冷." },];
