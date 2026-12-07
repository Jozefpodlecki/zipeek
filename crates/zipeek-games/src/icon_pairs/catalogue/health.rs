use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:ear",
        icon: IconData::LUCIDE_EAR,
        words: &[
            MappedWord {
                hanzi: "耳朵",
                pinyin: "ěr duo",
                gloss: "ear",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "听",
                pinyin: "tīng",
                gloss: "listen; hear",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "听觉",
                pinyin: "tīng jué",
                gloss: "sense of hearing",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "耳",
                pinyin: "ěr",
                gloss: "ear",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:activity",
        icon: IconData::LUCIDE_ACTIVITY,
        words: &[
            MappedWord {
                hanzi: "活动",
                pinyin: "huó dòng",
                gloss: "activity; move about",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "一举",
                pinyin: "yī jǔ",
                gloss: "one action; in one move",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:eye",
        icon: IconData::LUCIDE_EYE,
        words: &[
            MappedWord {
                hanzi: "眼睛",
                pinyin: "yǎn jing",
                gloss: "eye",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "看",
                pinyin: "kàn",
                gloss: "look; see; read",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "一眼",
                pinyin: "yī yǎn",
                gloss: "a glance",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "目",
                pinyin: "mù",
                gloss: "eye",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "眼",
                pinyin: "yǎn",
                gloss: "eye",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:shield-check",
        icon: IconData::LUCIDE_SHIELD_CHECK,
        words: &[
            MappedWord {
                hanzi: "安全",
                pinyin: "ān quán",
                gloss: "safety; safe",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "保护",
                pinyin: "bǎo hù",
                gloss: "protect",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "一定",
                pinyin: "yī dìng",
                gloss: "certainly; definite",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "防御",
                pinyin: "fáng yù",
                gloss: "defend against attack",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "防守",
                pinyin: "fáng shǒu",
                gloss: "defend a position",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:syringe",
        icon: IconData::LUCIDE_SYRINGE,
        words: &[
            MappedWord {
                hanzi: "注射器",
                pinyin: "zhù shè qì",
                gloss: "syringe",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "针筒",
                pinyin: "zhēn tǒng",
                gloss: "syringe",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "打针",
                pinyin: "dǎ zhēn",
                gloss: "get or give an injection",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "注射",
                pinyin: "zhù shè",
                gloss: "inject",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "疫苗",
                pinyin: "yì miáo",
                gloss: "vaccine",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "针管",
                pinyin: "zhēn guǎn",
                gloss: "syringe barrel",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "针剂",
                pinyin: "zhēn jì",
                gloss: "injectable medicine",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "接种",
                pinyin: "jiē zhòng",
                gloss: "inoculate",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:kit-medical",
        icon: IconData::FONT_AWESOME_SOLID_KIT_MEDICAL,
        words: &[
            MappedWord {
                hanzi: "急救箱",
                pinyin: "jí jiù xiāng",
                gloss: "first aid kit",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "急救",
                pinyin: "jí jiù",
                gloss: "first aid; emergency treatment",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "救护",
                pinyin: "jiù hù",
                gloss: "rescue and medical care",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "救急",
                pinyin: "jiù jí",
                gloss: "provide emergency help",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:x-ray",
        icon: IconData::FONT_AWESOME_SOLID_X_RAY,
        words: &[
            MappedWord {
                hanzi: "X光",
                pinyin: "X guāng",
                gloss: "X-ray",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "透视",
                pinyin: "tòu shì",
                gloss: "fluoroscopy; see through",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:disease",
        icon: IconData::FONT_AWESOME_SOLID_DISEASE,
        words: &[
            MappedWord {
                hanzi: "疾病",
                pinyin: "jí bìng",
                gloss: "disease",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "感染",
                pinyin: "gǎn rǎn",
                gloss: "infection; become infected",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "病菌",
                pinyin: "bìng jūn",
                gloss: "pathogen; germ",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:hospital-user",
        icon: IconData::FONT_AWESOME_SOLID_HOSPITAL_USER,
        words: &[
            MappedWord {
                hanzi: "病人",
                pinyin: "bìng rén",
                gloss: "patient; sick person",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "患者",
                pinyin: "huàn zhě",
                gloss: "patient",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "就医",
                pinyin: "jiù yī",
                gloss: "seek medical attention",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "病患",
                pinyin: "bìng huàn",
                gloss: "patient",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:siren",
        icon: IconData::LUCIDE_SIREN,
        words: &[
            MappedWord {
                hanzi: "警报器",
                pinyin: "jǐng bào qì",
                gloss: "siren; alarm device",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "报警",
                pinyin: "bào jǐng",
                gloss: "raise the alarm; call police",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "警报",
                pinyin: "jǐng bào",
                gloss: "alarm; alert",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:stethoscope",
        icon: IconData::FONT_AWESOME_SOLID_STETHOSCOPE,
        words: &[MappedWord {
            hanzi: "听诊器",
            pinyin: "tīng zhěn qì",
            gloss: "stethoscope",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:pills",
        icon: IconData::FONT_AWESOME_SOLID_PILLS,
        words: &[
            MappedWord {
                hanzi: "药片",
                pinyin: "yào piàn",
                gloss: "tablets",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "药丸",
                pinyin: "yào wán",
                gloss: "pill",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "药物",
                pinyin: "yào wù",
                gloss: "medication",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:bandage",
        icon: IconData::FONT_AWESOME_SOLID_BANDAGE,
        words: &[
            MappedWord {
                hanzi: "绷带",
                pinyin: "bēng dài",
                gloss: "bandage",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "包扎",
                pinyin: "bāo zā",
                gloss: "bandage a wound",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:wheelchair",
        icon: IconData::FONT_AWESOME_SOLID_WHEELCHAIR,
        words: &[MappedWord {
            hanzi: "轮椅",
            pinyin: "lún yǐ",
            gloss: "wheelchair",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:truck-medical",
        icon: IconData::FONT_AWESOME_SOLID_TRUCK_MEDICAL,
        words: &[MappedWord {
            hanzi: "救护车",
            pinyin: "jiù hù chē",
            gloss: "ambulance",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:mask-face",
        icon: IconData::FONT_AWESOME_SOLID_MASK_FACE,
        words: &[MappedWord {
            hanzi: "口罩",
            pinyin: "kǒu zhào",
            gloss: "face mask",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:virus",
        icon: IconData::FONT_AWESOME_SOLID_VIRUS,
        words: &[MappedWord {
            hanzi: "病毒",
            pinyin: "bìng dú",
            gloss: "virus",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:capsules",
        icon: IconData::FONT_AWESOME_SOLID_CAPSULES,
        words: &[MappedWord {
            hanzi: "胶囊",
            pinyin: "jiāo náng",
            gloss: "capsule",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:notes-medical",
        icon: IconData::FONT_AWESOME_SOLID_NOTES_MEDICAL,
        words: &[
            MappedWord {
                hanzi: "病历",
                pinyin: "bìng lì",
                gloss: "medical record",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "病案",
                pinyin: "bìng àn",
                gloss: "medical record",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:prescription",
        icon: IconData::FONT_AWESOME_SOLID_PRESCRIPTION,
        words: &[MappedWord {
            hanzi: "处方",
            pinyin: "chǔ fāng",
            gloss: "prescription",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bacteria",
        icon: IconData::FONT_AWESOME_SOLID_BACTERIA,
        words: &[MappedWord {
            hanzi: "细菌",
            pinyin: "xì jūn",
            gloss: "bacteria",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:accessibility",
        icon: IconData::LUCIDE_ACCESSIBILITY,
        words: &[MappedWord {
            hanzi: "无障碍",
            pinyin: "wú zhàng ài",
            gloss: "accessibility",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:heart-circle-bolt",
        icon: IconData::FONT_AWESOME_SOLID_HEART_CIRCLE_BOLT,
        words: &[MappedWord {
            hanzi: "心律不齐",
            pinyin: "xīn lǜ bù qí",
            gloss: "irregular heartbeat",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:lungs-virus",
        icon: IconData::FONT_AWESOME_SOLID_LUNGS_VIRUS,
        words: &[MappedWord {
            hanzi: "肺炎",
            pinyin: "fèi yán",
            gloss: "pneumonia",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:head-side-cough",
        icon: IconData::FONT_AWESOME_SOLID_HEAD_SIDE_COUGH,
        words: &[MappedWord {
            hanzi: "咳嗽",
            pinyin: "ké sou",
            gloss: "cough",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hand-holding-medical",
        icon: IconData::FONT_AWESOME_SOLID_HAND_HOLDING_MEDICAL,
        words: &[MappedWord {
            hanzi: "医护",
            pinyin: "yī hù",
            gloss: "medical care",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:staff-aesculapius",
        icon: IconData::FONT_AWESOME_SOLID_STAFF_AESCULAPIUS,
        words: &[MappedWord {
            hanzi: "医学",
            pinyin: "yī xué",
            gloss: "medicine",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:prescription-bottle",
        icon: IconData::FONT_AWESOME_SOLID_PRESCRIPTION_BOTTLE,
        words: &[MappedWord {
            hanzi: "药剂",
            pinyin: "yào jì",
            gloss: "medication",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:prescription-bottle-medical",
        icon: IconData::FONT_AWESOME_SOLID_PRESCRIPTION_BOTTLE_MEDICAL,
        words: &[MappedWord {
            hanzi: "处方药",
            pinyin: "chǔ fāng yào",
            gloss: "prescription medicine",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:viruses",
        icon: IconData::FONT_AWESOME_SOLID_VIRUSES,
        words: &[MappedWord {
            hanzi: "病毒感染",
            pinyin: "bìng dú gǎn rǎn",
            gloss: "viral infection",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:virus-slash",
        icon: IconData::FONT_AWESOME_SOLID_VIRUS_SLASH,
        words: &[MappedWord {
            hanzi: "防疫",
            pinyin: "fáng yì",
            gloss: "epidemic prevention",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:user-nurse",
        icon: IconData::FONT_AWESOME_SOLID_USER_NURSE,
        words: &[
            MappedWord {
                hanzi: "护士",
                pinyin: "hù shi",
                gloss: "nurse",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "护理",
                pinyin: "hù lǐ",
                gloss: "nursing care",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:user-doctor",
        icon: IconData::FONT_AWESOME_SOLID_USER_DOCTOR,
        words: &[
            MappedWord {
                hanzi: "医生",
                pinyin: "yī shēng",
                gloss: "doctor",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "大夫",
                pinyin: "dài fu",
                gloss: "physician",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "医师",
                pinyin: "yī shī",
                gloss: "physician",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:person-circle-plus",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_CIRCLE_PLUS,
        words: &[MappedWord {
            hanzi: "康复",
            pinyin: "kāng fù",
            gloss: "rehabilitation (assistance symbol)",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bed-pulse",
        icon: IconData::FONT_AWESOME_SOLID_BED_PULSE,
        words: &[MappedWord {
            hanzi: "病床",
            pinyin: "bìng chuáng",
            gloss: "hospital bed",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:hypnotize",
        icon: IconData::BOOTSTRAP_HYPNOTIZE,
        words: &[MappedWord {
            hanzi: "催眠",
            pinyin: "cuī mián",
            gloss: "hypnotise",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:head-side-virus",
        icon: IconData::FONT_AWESOME_SOLID_HEAD_SIDE_VIRUS,
        words: &[MappedWord {
            hanzi: "传染病",
            pinyin: "chuán rǎn bìng",
            gloss: "infectious disease",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:pulse-16",
        icon: IconData::OCTICONS_PULSE_16,
        words: &[MappedWord {
            hanzi: "心搏",
            pinyin: "xīn bó",
            gloss: "heartbeat",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:cigarette-off",
        icon: IconData::LUCIDE_CIGARETTE_OFF,
        words: &[MappedWord {
            hanzi: "戒烟",
            pinyin: "jiè yān",
            gloss: "quit smoking",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:mask-ventilator",
        icon: IconData::FONT_AWESOME_SOLID_MASK_VENTILATOR,
        words: &[MappedWord {
            hanzi: "呼吸机",
            pinyin: "hū xī jī",
            gloss: "ventilator",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:user-injured",
        icon: IconData::FONT_AWESOME_SOLID_USER_INJURED,
        words: &[MappedWord {
            hanzi: "伤员",
            pinyin: "shāng yuán",
            gloss: "injured person",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:eye-low-vision",
        icon: IconData::FONT_AWESOME_SOLID_EYE_LOW_VISION,
        words: &[MappedWord {
            hanzi: "弱视",
            pinyin: "ruò shì",
            gloss: "low vision",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:book-medical",
        icon: IconData::FONT_AWESOME_SOLID_BOOK_MEDICAL,
        words: &[MappedWord {
            hanzi: "医书",
            pinyin: "yī shū",
            gloss: "book about medicine",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:head-side-cough-slash",
        icon: IconData::FONT_AWESOME_SOLID_HEAD_SIDE_COUGH_SLASH,
        words: &[MappedWord {
            hanzi: "止咳",
            pinyin: "zhǐ ké",
            gloss: "suppress coughing",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:eye",
        icon: IconData::FONT_AWESOME_SOLID_EYE,
        words: &[MappedWord {
            hanzi: "眼睛",
            pinyin: "yǎn jing",
            gloss: "eye",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:syringe",
        icon: IconData::FONT_AWESOME_SOLID_SYRINGE,
        words: &[MappedWord {
            hanzi: "注射器",
            pinyin: "zhù shè qì",
            gloss: "syringe",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hands-bubbles",
        icon: IconData::FONT_AWESOME_SOLID_HANDS_BUBBLES,
        words: &[MappedWord {
            hanzi: "洗手",
            pinyin: "xǐ shǒu",
            gloss: "washing hands",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:head-side-mask",
        icon: IconData::FONT_AWESOME_SOLID_HEAD_SIDE_MASK,
        words: &[MappedWord {
            hanzi: "口罩",
            pinyin: "kǒu zhào",
            gloss: "face mask",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:poo",
        icon: IconData::FONT_AWESOME_SOLID_POO,
        words: &[MappedWord {
            hanzi: "粪便",
            pinyin: "fèn biàn",
            gloss: "feces",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:smoking",
        icon: IconData::FONT_AWESOME_SOLID_SMOKING,
        words: &[MappedWord {
            hanzi: "吸烟",
            pinyin: "xī yān",
            gloss: "smoking",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:suitcase-medical",
        icon: IconData::FONT_AWESOME_SOLID_SUITCASE_MEDICAL,
        words: &[MappedWord {
            hanzi: "急救箱",
            pinyin: "jí jiù xiāng",
            gloss: "first aid kit",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:tablets",
        icon: IconData::FONT_AWESOME_SOLID_TABLETS,
        words: &[MappedWord {
            hanzi: "药片",
            pinyin: "yào piàn",
            gloss: "tablets",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:ear",
        icon: IconData::BOOTSTRAP_EAR,
        words: &[MappedWord {
            hanzi: "耳朵",
            pinyin: "ěr duo",
            gloss: "ear",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:stethoscope",
        icon: IconData::LUCIDE_STETHOSCOPE,
        words: &[MappedWord {
            hanzi: "听诊器",
            pinyin: "tīng zhěn qì",
            gloss: "stethoscope",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:wheelchair-move",
        icon: IconData::FONT_AWESOME_SOLID_WHEELCHAIR_MOVE,
        words: &[MappedWord {
            hanzi: "轮椅",
            pinyin: "lún yǐ",
            gloss: "wheelchair",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:file-medical",
        icon: IconData::FONT_AWESOME_SOLID_FILE_MEDICAL,
        words: &[MappedWord {
            hanzi: "病历",
            pinyin: "bìng lì",
            gloss: "medical record",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hand-sparkles",
        icon: IconData::FONT_AWESOME_SOLID_HAND_SPARKLES,
        words: &[MappedWord {
            hanzi: "洗手",
            pinyin: "xǐ shǒu",
            gloss: "handwashing",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:journal-medical",
        icon: IconData::BOOTSTRAP_JOURNAL_MEDICAL,
        words: &[MappedWord {
            hanzi: "病历",
            pinyin: "bìng lì",
            gloss: "medical record",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:house-chimney-medical",
        icon: IconData::FONT_AWESOME_SOLID_HOUSE_CHIMNEY_MEDICAL,
        words: &[MappedWord {
            hanzi: "诊所",
            pinyin: "zhěn suǒ",
            gloss: "clinic",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:prescription-2",
        icon: IconData::BOOTSTRAP_PRESCRIPTION_2,
        words: &[MappedWord {
            hanzi: "药瓶",
            pinyin: "yào píng",
            gloss: "medicine bottle",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:universal-access",
        icon: IconData::BOOTSTRAP_UNIVERSAL_ACCESS,
        words: &[MappedWord {
            hanzi: "无障碍",
            pinyin: "wú zhàng ài",
            gloss: "accessibility",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:virus-2",
        icon: IconData::BOOTSTRAP_VIRUS_2,
        words: &[MappedWord {
            hanzi: "病毒",
            pinyin: "bìng dú",
            gloss: "virus",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:pulse-24",
        icon: IconData::OCTICONS_PULSE_24,
        words: &[MappedWord {
            hanzi: "脉搏",
            pinyin: "mài bó",
            gloss: "pulse",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:virus-covid-slash",
        icon: IconData::FONT_AWESOME_SOLID_VIRUS_COVID_SLASH,
        words: &[MappedWord {
            hanzi: "防疫",
            pinyin: "fáng yì",
            gloss: "epidemic prevention",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:capsule-pill",
        icon: IconData::BOOTSTRAP_CAPSULE_PILL,
        words: &[MappedWord {
            hanzi: "胶囊",
            pinyin: "jiāo náng",
            gloss: "capsule",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:briefcase-medical",
        icon: IconData::FONT_AWESOME_SOLID_BRIEFCASE_MEDICAL,
        words: &[MappedWord {
            hanzi: "急救箱",
            pinyin: "jí jiù xiāng",
            gloss: "first-aid kit",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:poop",
        icon: IconData::FONT_AWESOME_SOLID_POOP,
        words: &[MappedWord {
            hanzi: "粪便",
            pinyin: "fèn biàn",
            gloss: "feces",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:universal-access",
        icon: IconData::FONT_AWESOME_SOLID_UNIVERSAL_ACCESS,
        words: &[MappedWord {
            hanzi: "无障碍",
            pinyin: "wú zhàng ài",
            gloss: "accessibility",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:shield-heart",
        icon: IconData::FONT_AWESOME_SOLID_SHIELD_HEART,
        words: &[MappedWord {
            hanzi: "保护",
            pinyin: "bǎo hù",
            gloss: "protect",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:capsule",
        icon: IconData::BOOTSTRAP_CAPSULE,
        words: &[MappedWord {
            hanzi: "胶囊",
            pinyin: "jiāo náng",
            gloss: "capsule",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:laptop-medical",
        icon: IconData::FONT_AWESOME_SOLID_LAPTOP_MEDICAL,
        words: &[MappedWord {
            hanzi: "医疗",
            pinyin: "yī liáo",
            gloss: "medical care",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:clipboard-2-pulse",
        icon: IconData::BOOTSTRAP_CLIPBOARD_2_PULSE,
        words: &[MappedWord {
            hanzi: "体检",
            pinyin: "tǐ jiǎn",
            gloss: "medical examination",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:file-medical",
        icon: IconData::BOOTSTRAP_FILE_MEDICAL,
        words: &[MappedWord {
            hanzi: "病历",
            pinyin: "bìng lì",
            gloss: "medical record",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:virus-covid",
        icon: IconData::FONT_AWESOME_SOLID_VIRUS_COVID,
        words: &[MappedWord {
            hanzi: "冠状病毒",
            pinyin: "guān zhuàng bìng dú",
            gloss: "coronavirus",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:clipboard-pulse",
        icon: IconData::BOOTSTRAP_CLIPBOARD_PULSE,
        words: &[MappedWord {
            hanzi: "脉搏",
            pinyin: "mài bó",
            gloss: "pulse",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:star-of-life",
        icon: IconData::FONT_AWESOME_SOLID_STAR_OF_LIFE,
        words: &[MappedWord {
            hanzi: "急救",
            pinyin: "jí jiù",
            gloss: "emergency medical aid",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:vial-circle-check",
        icon: IconData::FONT_AWESOME_SOLID_VIAL_CIRCLE_CHECK,
        words: &[MappedWord {
            hanzi: "化验",
            pinyin: "huà yàn",
            gloss: "laboratory test",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:square-virus",
        icon: IconData::FONT_AWESOME_SOLID_SQUARE_VIRUS,
        words: &[MappedWord {
            hanzi: "病毒",
            pinyin: "bìng dú",
            gloss: "virus",
            kind: AssociationKind::Conceptual,
        }],
    },
];
