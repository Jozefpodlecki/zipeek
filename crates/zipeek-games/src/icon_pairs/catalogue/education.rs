use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:book-open",
        icon: IconData::LUCIDE_BOOK_OPEN,
        words: &[
            MappedWord {
                hanzi: "书",
                pinyin: "shū",
                gloss: "book",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "学习",
                pinyin: "xué xí",
                gloss: "study; learn",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "读书",
                pinyin: "dú shū",
                gloss: "read; study",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "课本",
                pinyin: "kè běn",
                gloss: "textbook",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "上课",
                pinyin: "shàng kè",
                gloss: "attend class; teach a class",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "下课",
                pinyin: "xià kè",
                gloss: "class ends",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "词",
                pinyin: "cí",
                gloss: "word; term",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "教科书",
                pinyin: "jiào kē shū",
                gloss: "textbook",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "书籍",
                pinyin: "shū jí",
                gloss: "books",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "阅读",
                pinyin: "yuè dú",
                gloss: "read",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "课文",
                pinyin: "kè wén",
                gloss: "lesson text",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "读者",
                pinyin: "dú zhě",
                gloss: "reader",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "读物",
                pinyin: "dú wù",
                gloss: "reading material",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "小说",
                pinyin: "xiǎo shuō",
                gloss: "novel",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "书本",
                pinyin: "shū běn",
                gloss: "book",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "阅览",
                pinyin: "yuè lǎn",
                gloss: "read or peruse",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "读书人",
                pinyin: "dú shū rén",
                gloss: "scholar",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:graduation-cap",
        icon: IconData::LUCIDE_GRADUATION_CAP,
        words: &[
            MappedWord {
                hanzi: "毕业",
                pinyin: "bì yè",
                gloss: "graduate",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "大学",
                pinyin: "dà xué",
                gloss: "university",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "学生",
                pinyin: "xué shēng",
                gloss: "student",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "上学",
                pinyin: "shàng xué",
                gloss: "go to school",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "上课",
                pinyin: "shàng kè",
                gloss: "attend class; teach a class",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "下课",
                pinyin: "xià kè",
                gloss: "class ends",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "毕业生",
                pinyin: "bì yè shēng",
                gloss: "graduate",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "学位",
                pinyin: "xué wèi",
                gloss: "academic degree",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "学士",
                pinyin: "xué shì",
                gloss: "bachelor's degree holder",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "硕士",
                pinyin: "shuò shì",
                gloss: "master's degree holder",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "博士",
                pinyin: "bó shì",
                gloss: "doctoral degree holder",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "学历",
                pinyin: "xué lì",
                gloss: "academic qualifications",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "校友",
                pinyin: "xiào yǒu",
                gloss: "alumnus or alumna",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "学业",
                pinyin: "xué yè",
                gloss: "academic studies",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:pencil",
        icon: IconData::LUCIDE_PENCIL,
        words: &[
            MappedWord {
                hanzi: "铅笔",
                pinyin: "qiān bǐ",
                gloss: "pencil",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "笔",
                pinyin: "bǐ",
                gloss: "pen; writing instrument",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "写字",
                pinyin: "xiě zì",
                gloss: "write characters",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "学习",
                pinyin: "xué xí",
                gloss: "study; learn",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "书写",
                pinyin: "shū xiě",
                gloss: "write",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:list-ordered",
        icon: IconData::LUCIDE_LIST_ORDERED,
        words: &[
            MappedWord {
                hanzi: "顺序",
                pinyin: "shùn xù",
                gloss: "order; sequence",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "编号",
                pinyin: "biān hào",
                gloss: "number; assign an identifier",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "数",
                pinyin: "shǔ",
                gloss: "count items",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "数数",
                pinyin: "shǔ shù",
                gloss: "count one by one",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "计数",
                pinyin: "jì shù",
                gloss: "keep a count",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:bookmark",
        icon: IconData::LUCIDE_BOOKMARK,
        words: &[MappedWord {
            hanzi: "书签",
            pinyin: "shū qiān",
            gloss: "bookmark",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:eraser",
        icon: IconData::LUCIDE_ERASER,
        words: &[
            MappedWord {
                hanzi: "橡皮",
                pinyin: "xiàng pí",
                gloss: "eraser",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "橡皮擦",
                pinyin: "xiàng pí cā",
                gloss: "eraser",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "擦掉",
                pinyin: "cā diào",
                gloss: "rub out; erase",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:highlighter",
        icon: IconData::LUCIDE_HIGHLIGHTER,
        words: &[
            MappedWord {
                hanzi: "荧光笔",
                pinyin: "yíng guāng bǐ",
                gloss: "highlighter",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "重点",
                pinyin: "zhòng diǎn",
                gloss: "key point",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "标注",
                pinyin: "biāo zhù",
                gloss: "annotate; mark",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:ruler",
        icon: IconData::LUCIDE_RULER,
        words: &[
            MappedWord {
                hanzi: "尺子",
                pinyin: "chǐ zi",
                gloss: "ruler",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "直尺",
                pinyin: "zhí chǐ",
                gloss: "straight ruler",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "测量",
                pinyin: "cè liáng",
                gloss: "measure",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "长度",
                pinyin: "cháng dù",
                gloss: "length",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "刻度",
                pinyin: "kè dù",
                gloss: "graduated scale",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:clipboard-list",
        icon: IconData::LUCIDE_CLIPBOARD_LIST,
        words: &[
            MappedWord {
                hanzi: "清单",
                pinyin: "qīng dān",
                gloss: "checklist; list",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "记录",
                pinyin: "jì lù",
                gloss: "record; take notes",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "登记",
                pinyin: "dēng jì",
                gloss: "register; record",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:chalkboard",
        icon: IconData::FONT_AWESOME_SOLID_CHALKBOARD,
        words: &[
            MappedWord {
                hanzi: "黑板",
                pinyin: "hēi bǎn",
                gloss: "blackboard",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "板书",
                pinyin: "bǎn shū",
                gloss: "writing on a blackboard",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "粉笔",
                pinyin: "fěn bǐ",
                gloss: "chalk",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:chalkboard-user",
        icon: IconData::FONT_AWESOME_SOLID_CHALKBOARD_USER,
        words: &[
            MappedWord {
                hanzi: "老师",
                pinyin: "lǎo shī",
                gloss: "teacher",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "教师",
                pinyin: "jiào shī",
                gloss: "teacher",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "教学",
                pinyin: "jiào xué",
                gloss: "teaching",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "授课",
                pinyin: "shòu kè",
                gloss: "give a lesson",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:scroll",
        icon: IconData::LUCIDE_SCROLL,
        words: &[
            MappedWord {
                hanzi: "卷轴",
                pinyin: "juàn zhóu",
                gloss: "scroll",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "古文",
                pinyin: "gǔ wén",
                gloss: "classical Chinese text",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "文献",
                pinyin: "wén xiàn",
                gloss: "documentary literature",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:certificate",
        icon: IconData::FONT_AWESOME_SOLID_CERTIFICATE,
        words: &[
            MappedWord {
                hanzi: "证书",
                pinyin: "zhèng shū",
                gloss: "certificate",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "文凭",
                pinyin: "wén píng",
                gloss: "diploma",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "资格",
                pinyin: "zī gé",
                gloss: "qualification",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "认证",
                pinyin: "rèn zhèng",
                gloss: "certification",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:briefcase",
        icon: IconData::LUCIDE_BRIEFCASE,
        words: &[
            MappedWord {
                hanzi: "公文包",
                pinyin: "gōng wén bāo",
                gloss: "briefcase",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "上班",
                pinyin: "shàng bān",
                gloss: "go to work",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "办公",
                pinyin: "bàn gōng",
                gloss: "office work",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "职员",
                pinyin: "zhí yuán",
                gloss: "staff member",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:book-atlas",
        icon: IconData::FONT_AWESOME_SOLID_BOOK_ATLAS,
        words: &[MappedWord {
            hanzi: "地图册",
            pinyin: "dì tú cè",
            gloss: "atlas",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:book-bible",
        icon: IconData::FONT_AWESOME_SOLID_BOOK_BIBLE,
        words: &[MappedWord {
            hanzi: "圣经",
            pinyin: "Shèng jīng",
            gloss: "Bible",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:book-quran",
        icon: IconData::FONT_AWESOME_SOLID_BOOK_QURAN,
        words: &[MappedWord {
            hanzi: "古兰经",
            pinyin: "Gǔ lán jīng",
            gloss: "Quran",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:file-question",
        icon: IconData::LUCIDE_FILE_QUESTION,
        words: &[MappedWord {
            hanzi: "试题",
            pinyin: "shì tí",
            gloss: "exam question",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:library",
        icon: IconData::LUCIDE_LIBRARY,
        words: &[MappedWord {
            hanzi: "图书馆",
            pinyin: "tú shū guǎn",
            gloss: "library",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:file-signature",
        icon: IconData::FONT_AWESOME_SOLID_FILE_SIGNATURE,
        words: &[
            MappedWord {
                hanzi: "签字",
                pinyin: "qiān zì",
                gloss: "sign a document",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "签署",
                pinyin: "qiān shǔ",
                gloss: "sign an agreement",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:book-open-reader",
        icon: IconData::FONT_AWESOME_SOLID_BOOK_OPEN_READER,
        words: &[MappedWord {
            hanzi: "朗读",
            pinyin: "lǎng dú",
            gloss: "read aloud",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:clipboard-question",
        icon: IconData::FONT_AWESOME_SOLID_CLIPBOARD_QUESTION,
        words: &[MappedWord {
            hanzi: "问卷",
            pinyin: "wèn juàn",
            gloss: "questionnaire",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:section",
        icon: IconData::FONT_AWESOME_SOLID_SECTION,
        words: &[MappedWord {
            hanzi: "章节",
            pinyin: "zhāng jié",
            gloss: "section",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:book-journal-whills",
        icon: IconData::FONT_AWESOME_SOLID_BOOK_JOURNAL_WHILLS,
        words: &[MappedWord {
            hanzi: "日志",
            pinyin: "rì zhì",
            gloss: "journal",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:font",
        icon: IconData::FONT_AWESOME_SOLID_FONT,
        words: &[
            MappedWord {
                hanzi: "字体",
                pinyin: "zì tǐ",
                gloss: "typeface",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "文字",
                pinyin: "wén zì",
                gloss: "written characters",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:italic",
        icon: IconData::FONT_AWESOME_SOLID_ITALIC,
        words: &[MappedWord {
            hanzi: "斜体",
            pinyin: "xié tǐ",
            gloss: "italic",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bold",
        icon: IconData::FONT_AWESOME_SOLID_BOLD,
        words: &[MappedWord {
            hanzi: "粗体",
            pinyin: "cū tǐ",
            gloss: "bold type",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:underline",
        icon: IconData::FONT_AWESOME_SOLID_UNDERLINE,
        words: &[MappedWord {
            hanzi: "下划线",
            pinyin: "xià huà xiàn",
            gloss: "underline",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:paragraph",
        icon: IconData::FONT_AWESOME_SOLID_PARAGRAPH,
        words: &[MappedWord {
            hanzi: "段落",
            pinyin: "duàn luò",
            gloss: "paragraph",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:clipboard-check",
        icon: IconData::FONT_AWESOME_SOLID_CLIPBOARD_CHECK,
        words: &[MappedWord {
            hanzi: "核对",
            pinyin: "hé duì",
            gloss: "checking",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:file-pen",
        icon: IconData::FONT_AWESOME_SOLID_FILE_PEN,
        words: &[MappedWord {
            hanzi: "文稿",
            pinyin: "wén gǎo",
            gloss: "manuscript",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:signature",
        icon: IconData::FONT_AWESOME_SOLID_SIGNATURE,
        words: &[MappedWord {
            hanzi: "签名",
            pinyin: "qiān míng",
            gloss: "signature",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:file-earmark-ruled",
        icon: IconData::BOOTSTRAP_FILE_EARMARK_RULED,
        words: &[MappedWord {
            hanzi: "稿纸",
            pinyin: "gǎo zhǐ",
            gloss: "ruled manuscript paper",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:spell-check",
        icon: IconData::FONT_AWESOME_SOLID_SPELL_CHECK,
        words: &[MappedWord {
            hanzi: "拼写",
            pinyin: "pīn xiě",
            gloss: "spelling",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:marker",
        icon: IconData::FONT_AWESOME_SOLID_MARKER,
        words: &[MappedWord {
            hanzi: "记号笔",
            pinyin: "jì hao bǐ",
            gloss: "marker pen",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:pen-fancy",
        icon: IconData::FONT_AWESOME_SOLID_PEN_FANCY,
        words: &[MappedWord {
            hanzi: "钢笔",
            pinyin: "gāng bǐ",
            gloss: "fountain pen",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:pen-ruler",
        icon: IconData::FONT_AWESOME_SOLID_PEN_RULER,
        words: &[MappedWord {
            hanzi: "文具",
            pinyin: "wén jù",
            gloss: "stationery",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:indent",
        icon: IconData::FONT_AWESOME_SOLID_INDENT,
        words: &[MappedWord {
            hanzi: "缩进",
            pinyin: "suō jìn",
            gloss: "indentation",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:text-height",
        icon: IconData::FONT_AWESOME_SOLID_TEXT_HEIGHT,
        words: &[MappedWord {
            hanzi: "字号",
            pinyin: "zì hào",
            gloss: "font size",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:user-check",
        icon: IconData::FONT_AWESOME_SOLID_USER_CHECK,
        words: &[MappedWord {
            hanzi: "考勤",
            pinyin: "kǎo qín",
            gloss: "attendance check",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:type-h1",
        icon: IconData::BOOTSTRAP_TYPE_H_1,
        words: &[MappedWord {
            hanzi: "标题",
            pinyin: "biāo tí",
            gloss: "heading",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:type-h2",
        icon: IconData::BOOTSTRAP_TYPE_H_2,
        words: &[MappedWord {
            hanzi: "小标题",
            pinyin: "xiǎo biāo tí",
            gloss: "subheading",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:type-strikethrough",
        icon: IconData::BOOTSTRAP_TYPE_STRIKETHROUGH,
        words: &[MappedWord {
            hanzi: "划掉",
            pinyin: "huà diào",
            gloss: "cross out",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:journal",
        icon: IconData::BOOTSTRAP_JOURNAL,
        words: &[MappedWord {
            hanzi: "笔记本",
            pinyin: "bǐ jì běn",
            gloss: "notebook",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:journal-text",
        icon: IconData::BOOTSTRAP_JOURNAL_TEXT,
        words: &[MappedWord {
            hanzi: "日记",
            pinyin: "rì jì",
            gloss: "diary",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:braces",
        icon: IconData::BOOTSTRAP_BRACES,
        words: &[MappedWord {
            hanzi: "花括号",
            pinyin: "huā kuò hào",
            gloss: "curly braces",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:clipboard",
        icon: IconData::BOOTSTRAP_CLIPBOARD,
        words: &[MappedWord {
            hanzi: "写字板",
            pinyin: "xiě zì bǎn",
            gloss: "clipboard",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:projector",
        icon: IconData::BOOTSTRAP_PROJECTOR,
        words: &[MappedWord {
            hanzi: "投影仪",
            pinyin: "tóu yǐng yí",
            gloss: "projector",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:thumbtack",
        icon: IconData::FONT_AWESOME_SOLID_THUMBTACK,
        words: &[MappedWord {
            hanzi: "大头钉",
            pinyin: "dà tóu dīng",
            gloss: "drawing pin",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:archive-box",
        icon: IconData::HEROICONS_OUTLINE_ARCHIVE_BOX,
        words: &[MappedWord {
            hanzi: "档案盒",
            pinyin: "dàng àn hé",
            gloss: "archive box",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:album",
        icon: IconData::LUCIDE_ALBUM,
        words: &[MappedWord {
            hanzi: "特辑",
            pinyin: "tè jí",
            gloss: "special album",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:sticker",
        icon: IconData::LUCIDE_STICKER,
        words: &[MappedWord {
            hanzi: "贴纸",
            pinyin: "tiē zhǐ",
            gloss: "sticker",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:sticky-note",
        icon: IconData::LUCIDE_STICKY_NOTE,
        words: &[MappedWord {
            hanzi: "便利贴",
            pinyin: "biàn lì tiē",
            gloss: "sticky note",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:book",
        icon: IconData::LUCIDE_BOOK,
        words: &[MappedWord {
            hanzi: "册子",
            pinyin: "cè zi",
            gloss: "booklet",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:edit",
        icon: IconData::LUCIDE_EDIT,
        words: &[MappedWord {
            hanzi: "编辑",
            pinyin: "biān jí",
            gloss: "edit",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:files",
        icon: IconData::LUCIDE_FILES,
        words: &[MappedWord {
            hanzi: "案卷",
            pinyin: "àn juàn",
            gloss: "case files",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:dash",
        icon: IconData::BOOTSTRAP_DASH,
        words: &[MappedWord {
            hanzi: "破折号",
            pinyin: "pò zhé hào",
            gloss: "dash punctuation",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:code-of-conduct-16",
        icon: IconData::OCTICONS_CODE_OF_CONDUCT_16,
        words: &[MappedWord {
            hanzi: "行为准则",
            pinyin: "xíng wéi zhǔn zé",
            gloss: "code of conduct",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:note-16",
        icon: IconData::OCTICONS_NOTE_16,
        words: &[MappedWord {
            hanzi: "便签",
            pinyin: "biàn qiān",
            gloss: "short note",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:user-graduate",
        icon: IconData::FONT_AWESOME_SOLID_USER_GRADUATE,
        words: &[MappedWord {
            hanzi: "毕业典礼",
            pinyin: "bì yè diǎn lǐ",
            gloss: "graduation ceremony",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:file-prescription",
        icon: IconData::FONT_AWESOME_SOLID_FILE_PRESCRIPTION,
        words: &[MappedWord {
            hanzi: "药方",
            pinyin: "yào fāng",
            gloss: "prescription",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:baseline",
        icon: IconData::LUCIDE_BASELINE,
        words: &[MappedWord {
            hanzi: "基线",
            pinyin: "jī xiàn",
            gloss: "line that printed letters rest on",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:0",
        icon: IconData::FONT_AWESOME_SOLID_0,
        words: &[MappedWord {
            hanzi: "零",
            pinyin: "líng",
            gloss: "zero",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:1",
        icon: IconData::FONT_AWESOME_SOLID_1,
        words: &[MappedWord {
            hanzi: "一",
            pinyin: "yī",
            gloss: "one",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:2",
        icon: IconData::FONT_AWESOME_SOLID_2,
        words: &[MappedWord {
            hanzi: "二",
            pinyin: "èr",
            gloss: "two",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:3",
        icon: IconData::FONT_AWESOME_SOLID_3,
        words: &[MappedWord {
            hanzi: "三",
            pinyin: "sān",
            gloss: "three",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:4",
        icon: IconData::FONT_AWESOME_SOLID_4,
        words: &[MappedWord {
            hanzi: "四",
            pinyin: "sì",
            gloss: "four",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:5",
        icon: IconData::FONT_AWESOME_SOLID_5,
        words: &[MappedWord {
            hanzi: "五",
            pinyin: "wǔ",
            gloss: "five",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:6",
        icon: IconData::FONT_AWESOME_SOLID_6,
        words: &[MappedWord {
            hanzi: "六",
            pinyin: "liù",
            gloss: "six",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:7",
        icon: IconData::FONT_AWESOME_SOLID_7,
        words: &[MappedWord {
            hanzi: "七",
            pinyin: "qī",
            gloss: "seven",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:8",
        icon: IconData::FONT_AWESOME_SOLID_8,
        words: &[MappedWord {
            hanzi: "八",
            pinyin: "bā",
            gloss: "eight",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:9",
        icon: IconData::FONT_AWESOME_SOLID_9,
        words: &[MappedWord {
            hanzi: "九",
            pinyin: "jiǔ",
            gloss: "nine",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:book",
        icon: IconData::FONT_AWESOME_SOLID_BOOK,
        words: &[MappedWord {
            hanzi: "册子",
            pinyin: "cè zi",
            gloss: "booklet",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:book-open",
        icon: IconData::FONT_AWESOME_SOLID_BOOK_OPEN,
        words: &[MappedWord {
            hanzi: "书",
            pinyin: "shū",
            gloss: "book",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:briefcase",
        icon: IconData::FONT_AWESOME_SOLID_BRIEFCASE,
        words: &[MappedWord {
            hanzi: "公文包",
            pinyin: "gōng wén bāo",
            gloss: "briefcase",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:clipboard-list",
        icon: IconData::FONT_AWESOME_SOLID_CLIPBOARD_LIST,
        words: &[MappedWord {
            hanzi: "清单",
            pinyin: "qīng dān",
            gloss: "checklist; list",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:eraser",
        icon: IconData::FONT_AWESOME_SOLID_ERASER,
        words: &[MappedWord {
            hanzi: "橡皮擦",
            pinyin: "xiàng pí cā",
            gloss: "eraser",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:graduation-cap",
        icon: IconData::FONT_AWESOME_SOLID_GRADUATION_CAP,
        words: &[MappedWord {
            hanzi: "毕业",
            pinyin: "bì yè",
            gloss: "graduate",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:highlighter",
        icon: IconData::FONT_AWESOME_SOLID_HIGHLIGHTER,
        words: &[MappedWord {
            hanzi: "荧光笔",
            pinyin: "yíng guāng bǐ",
            gloss: "highlighter",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:pencil",
        icon: IconData::FONT_AWESOME_SOLID_PENCIL,
        words: &[MappedWord {
            hanzi: "铅笔",
            pinyin: "qiān bǐ",
            gloss: "pencil",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:ruler",
        icon: IconData::FONT_AWESOME_SOLID_RULER,
        words: &[MappedWord {
            hanzi: "尺子",
            pinyin: "chǐ zi",
            gloss: "ruler",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:scroll",
        icon: IconData::FONT_AWESOME_SOLID_SCROLL,
        words: &[MappedWord {
            hanzi: "卷轴",
            pinyin: "juàn zhóu",
            gloss: "scroll",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:briefcase",
        icon: IconData::BOOTSTRAP_BRIEFCASE,
        words: &[MappedWord {
            hanzi: "公文包",
            pinyin: "gōng wén bāo",
            gloss: "briefcase",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:eraser",
        icon: IconData::BOOTSTRAP_ERASER,
        words: &[MappedWord {
            hanzi: "橡皮擦",
            pinyin: "xiàng pí cā",
            gloss: "eraser",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:pencil",
        icon: IconData::BOOTSTRAP_PENCIL,
        words: &[MappedWord {
            hanzi: "铅笔",
            pinyin: "qiān bǐ",
            gloss: "pencil",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:curly-braces",
        icon: IconData::LUCIDE_CURLY_BRACES,
        words: &[MappedWord {
            hanzi: "花括号",
            pinyin: "huā kuò hào",
            gloss: "curly braces",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:subscript",
        icon: IconData::LUCIDE_SUBSCRIPT,
        words: &[MappedWord {
            hanzi: "下标",
            pinyin: "xià biāo",
            gloss: "subscript",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:superscript",
        icon: IconData::LUCIDE_SUPERSCRIPT,
        words: &[MappedWord {
            hanzi: "上标",
            pinyin: "shàng biāo",
            gloss: "superscript",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:underline",
        icon: IconData::LUCIDE_UNDERLINE,
        words: &[MappedWord {
            hanzi: "下划线",
            pinyin: "xià huà xiàn",
            gloss: "underline",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:clipboard-user",
        icon: IconData::FONT_AWESOME_SOLID_CLIPBOARD_USER,
        words: &[MappedWord {
            hanzi: "档案",
            pinyin: "dàng àn",
            gloss: "personal file",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:calculator",
        icon: IconData::HEROICONS_OUTLINE_CALCULATOR,
        words: &[MappedWord {
            hanzi: "计算器",
            pinyin: "jì suàn qì",
            gloss: "calculator",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:presentation-chart-line",
        icon: IconData::HEROICONS_OUTLINE_PRESENTATION_CHART_LINE,
        words: &[MappedWord {
            hanzi: "演示",
            pinyin: "yǎn shì",
            gloss: "presentation",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:presentation-chart-bar",
        icon: IconData::HEROICONS_OUTLINE_PRESENTATION_CHART_BAR,
        words: &[MappedWord {
            hanzi: "演示",
            pinyin: "yǎn shì",
            gloss: "presentation",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:mortar-board-24",
        icon: IconData::OCTICONS_MORTAR_BOARD_24,
        words: &[MappedWord {
            hanzi: "毕业",
            pinyin: "bì yè",
            gloss: "graduation",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:italic",
        icon: IconData::LUCIDE_ITALIC,
        words: &[MappedWord {
            hanzi: "斜体",
            pinyin: "xié tǐ",
            gloss: "italic type",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:bold",
        icon: IconData::LUCIDE_BOLD,
        words: &[MappedWord {
            hanzi: "粗体",
            pinyin: "cū tǐ",
            gloss: "bold type",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:list-ol",
        icon: IconData::FONT_AWESOME_SOLID_LIST_OL,
        words: &[MappedWord {
            hanzi: "编号",
            pinyin: "biān hào",
            gloss: "numbering",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:quote-right",
        icon: IconData::FONT_AWESOME_SOLID_QUOTE_RIGHT,
        words: &[MappedWord {
            hanzi: "引号",
            pinyin: "yǐn hào",
            gloss: "quotation marks",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:book-bookmark",
        icon: IconData::FONT_AWESOME_SOLID_BOOK_BOOKMARK,
        words: &[MappedWord {
            hanzi: "书签",
            pinyin: "shū qiān",
            gloss: "bookmark",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:list-check",
        icon: IconData::FONT_AWESOME_SOLID_LIST_CHECK,
        words: &[MappedWord {
            hanzi: "清单",
            pinyin: "qīng dān",
            gloss: "checklist",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:clipboard",
        icon: IconData::LUCIDE_CLIPBOARD,
        words: &[MappedWord {
            hanzi: "写字板",
            pinyin: "xiě zì bǎn",
            gloss: "clipboard",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:stickies",
        icon: IconData::BOOTSTRAP_STICKIES,
        words: &[MappedWord {
            hanzi: "便签",
            pinyin: "biàn qiān",
            gloss: "sticky notes",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:type-bold",
        icon: IconData::BOOTSTRAP_TYPE_BOLD,
        words: &[MappedWord {
            hanzi: "粗体",
            pinyin: "cū tǐ",
            gloss: "bold type",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:type-italic",
        icon: IconData::BOOTSTRAP_TYPE_ITALIC,
        words: &[MappedWord {
            hanzi: "斜体",
            pinyin: "xié tǐ",
            gloss: "italic type",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:type-underline",
        icon: IconData::BOOTSTRAP_TYPE_UNDERLINE,
        words: &[MappedWord {
            hanzi: "下划线",
            pinyin: "xià huà xiàn",
            gloss: "underline",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-solid:paper-clip",
        icon: IconData::HEROICONS_SOLID_PAPER_CLIP,
        words: &[MappedWord {
            hanzi: "回形针",
            pinyin: "huí xíng zhēn",
            gloss: "paper clip",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:book-open",
        icon: IconData::HEROICONS_OUTLINE_BOOK_OPEN,
        words: &[MappedWord {
            hanzi: "书本",
            pinyin: "shū běn",
            gloss: "book",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:clipboard-document-list",
        icon: IconData::HEROICONS_OUTLINE_CLIPBOARD_DOCUMENT_LIST,
        words: &[MappedWord {
            hanzi: "清单",
            pinyin: "qīng dān",
            gloss: "checklist",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:document-magnifying-glass",
        icon: IconData::HEROICONS_OUTLINE_DOCUMENT_MAGNIFYING_GLASS,
        words: &[MappedWord {
            hanzi: "查阅",
            pinyin: "chá yuè",
            gloss: "consult a document",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:table-cells",
        icon: IconData::HEROICONS_OUTLINE_TABLE_CELLS,
        words: &[MappedWord {
            hanzi: "表格",
            pinyin: "biǎo gé",
            gloss: "table",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:clipboard-document-check",
        icon: IconData::HEROICONS_OUTLINE_CLIPBOARD_DOCUMENT_CHECK,
        words: &[MappedWord {
            hanzi: "核对",
            pinyin: "hé duì",
            gloss: "check against a list",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:rectangle-list",
        icon: IconData::FONT_AWESOME_SOLID_RECTANGLE_LIST,
        words: &[MappedWord {
            hanzi: "清单",
            pinyin: "qīng dān",
            gloss: "list",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:clipboard-edit",
        icon: IconData::LUCIDE_CLIPBOARD_EDIT,
        words: &[MappedWord {
            hanzi: "记录",
            pinyin: "jì lù",
            gloss: "record in writing",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:list-ordered-24",
        icon: IconData::OCTICONS_LIST_ORDERED_24,
        words: &[MappedWord {
            hanzi: "序号",
            pinyin: "xù hào",
            gloss: "sequence number",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:journal-bookmark",
        icon: IconData::BOOTSTRAP_JOURNAL_BOOKMARK,
        words: &[MappedWord {
            hanzi: "笔记本",
            pinyin: "bǐ jì běn",
            gloss: "notebook",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:text-wrap",
        icon: IconData::BOOTSTRAP_TEXT_WRAP,
        words: &[MappedWord {
            hanzi: "换行",
            pinyin: "huàn háng",
            gloss: "line wrapping",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:file-font",
        icon: IconData::BOOTSTRAP_FILE_FONT,
        words: &[MappedWord {
            hanzi: "字体",
            pinyin: "zì tǐ",
            gloss: "typeface; font",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:journal-richtext",
        icon: IconData::BOOTSTRAP_JOURNAL_RICHTEXT,
        words: &[MappedWord {
            hanzi: "笔记",
            pinyin: "bǐ jì",
            gloss: "written notes",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:quote",
        icon: IconData::BOOTSTRAP_QUOTE,
        words: &[MappedWord {
            hanzi: "引用",
            pinyin: "yǐn yòng",
            gloss: "quote",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:spellcheck",
        icon: IconData::BOOTSTRAP_SPELLCHECK,
        words: &[MappedWord {
            hanzi: "拼写",
            pinyin: "pīn xiě",
            gloss: "spelling",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:blockquote-left",
        icon: IconData::BOOTSTRAP_BLOCKQUOTE_LEFT,
        words: &[MappedWord {
            hanzi: "引语",
            pinyin: "yǐn yǔ",
            gloss: "quotation",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:chat-quote",
        icon: IconData::BOOTSTRAP_CHAT_QUOTE,
        words: &[MappedWord {
            hanzi: "引语",
            pinyin: "yǐn yǔ",
            gloss: "quotation",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:journals",
        icon: IconData::BOOTSTRAP_JOURNALS,
        words: &[MappedWord {
            hanzi: "笔记本",
            pinyin: "bǐ jì běn",
            gloss: "notebooks",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:sticky",
        icon: IconData::BOOTSTRAP_STICKY,
        words: &[MappedWord {
            hanzi: "便签",
            pinyin: "biàn qiān",
            gloss: "sticky note",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:typography-16",
        icon: IconData::OCTICONS_TYPOGRAPHY_16,
        words: &[MappedWord {
            hanzi: "排版",
            pinyin: "pái bǎn",
            gloss: "typesetting",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-badge",
        icon: IconData::LUCIDE_FILE_BADGE,
        words: &[MappedWord {
            hanzi: "证书",
            pinyin: "zhèng shū",
            gloss: "certificate",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:layout-list",
        icon: IconData::LUCIDE_LAYOUT_LIST,
        words: &[MappedWord {
            hanzi: "清单",
            pinyin: "qīng dān",
            gloss: "list",
            kind: AssociationKind::Direct,
        }],
    },
];
