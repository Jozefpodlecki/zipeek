use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:cpu",
        icon: IconData::LUCIDE_CPU,
        words: &[
            MappedWord {
                hanzi: "芯片",
                pinyin: "xīn piàn",
                gloss: "chip; microchip",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "处理器",
                pinyin: "chǔ lǐ qì",
                gloss: "processor",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "中央处理器",
                pinyin: "zhōng yāng chǔ lǐ qì",
                gloss: "central processing unit",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:keyboard",
        icon: IconData::LUCIDE_KEYBOARD,
        words: &[
            MappedWord {
                hanzi: "键盘",
                pinyin: "jiàn pán",
                gloss: "keyboard",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "打字",
                pinyin: "dǎ zì",
                gloss: "type",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "键入",
                pinyin: "jiàn rù",
                gloss: "type in",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "按键",
                pinyin: "àn jiàn",
                gloss: "key or button",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:headphones",
        icon: IconData::LUCIDE_HEADPHONES,
        words: &[
            MappedWord {
                hanzi: "耳机",
                pinyin: "ěr jī",
                gloss: "earphones; headphones",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "头戴式耳机",
                pinyin: "tóu dài shì ěr jī",
                gloss: "over-ear or on-ear headphones",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:plug",
        icon: IconData::LUCIDE_PLUG,
        words: &[
            MappedWord {
                hanzi: "插头",
                pinyin: "chā tóu",
                gloss: "electrical plug",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "插座",
                pinyin: "chā zuò",
                gloss: "socket; outlet",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:database",
        icon: IconData::LUCIDE_DATABASE,
        words: &[MappedWord {
            hanzi: "数据库",
            pinyin: "shù jù kù",
            gloss: "database",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:server",
        icon: IconData::LUCIDE_SERVER,
        words: &[MappedWord {
            hanzi: "服务器",
            pinyin: "fú wù qì",
            gloss: "server",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:code",
        icon: IconData::LUCIDE_CODE,
        words: &[
            MappedWord {
                hanzi: "代码",
                pinyin: "dài mǎ",
                gloss: "code",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "编程",
                pinyin: "biān chéng",
                gloss: "programming",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "程序设计",
                pinyin: "chéng xù shè jì",
                gloss: "programming",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:terminal",
        icon: IconData::LUCIDE_TERMINAL,
        words: &[MappedWord {
            hanzi: "终端",
            pinyin: "zhōng duān",
            gloss: "terminal",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:image",
        icon: IconData::LUCIDE_IMAGE,
        words: &[
            MappedWord {
                hanzi: "图片",
                pinyin: "tú piàn",
                gloss: "picture",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "图像",
                pinyin: "tú xiàng",
                gloss: "image",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:folder",
        icon: IconData::LUCIDE_FOLDER,
        words: &[MappedWord {
            hanzi: "文件夹",
            pinyin: "wén jiàn jiā",
            gloss: "folder",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:file-text",
        icon: IconData::LUCIDE_FILE_TEXT,
        words: &[
            MappedWord {
                hanzi: "文件",
                pinyin: "wén jiàn",
                gloss: "document; file",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "文档",
                pinyin: "wén dàng",
                gloss: "document",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "信",
                pinyin: "xìn",
                gloss: "letter; message",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "上报",
                pinyin: "shàng bào",
                gloss: "report to superiors",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "文本",
                pinyin: "wén běn",
                gloss: "text document",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:download",
        icon: IconData::LUCIDE_DOWNLOAD,
        words: &[MappedWord {
            hanzi: "下载",
            pinyin: "xià zǎi",
            gloss: "download",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:upload",
        icon: IconData::LUCIDE_UPLOAD,
        words: &[MappedWord {
            hanzi: "上传",
            pinyin: "shàng chuán",
            gloss: "upload",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:save",
        icon: IconData::LUCIDE_SAVE,
        words: &[MappedWord {
            hanzi: "保存",
            pinyin: "bǎo cún",
            gloss: "save; preserve",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:search",
        icon: IconData::LUCIDE_SEARCH,
        words: &[
            MappedWord {
                hanzi: "搜索",
                pinyin: "sōu suǒ",
                gloss: "search",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "查找",
                pinyin: "chá zhǎo",
                gloss: "look up; search for",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "求",
                pinyin: "qiú",
                gloss: "seek; request",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "检索",
                pinyin: "jiǎn suǒ",
                gloss: "retrieve information",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:settings",
        icon: IconData::LUCIDE_SETTINGS,
        words: &[MappedWord {
            hanzi: "设置",
            pinyin: "shè zhì",
            gloss: "settings; configure",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:copy",
        icon: IconData::LUCIDE_COPY,
        words: &[
            MappedWord {
                hanzi: "复制",
                pinyin: "fù zhì",
                gloss: "copy; duplicate",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "拷贝",
                pinyin: "kǎo bèi",
                gloss: "copy",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:scan-line",
        icon: IconData::LUCIDE_SCAN_LINE,
        words: &[MappedWord {
            hanzi: "扫描",
            pinyin: "sǎo miáo",
            gloss: "scan",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:file-box",
        icon: IconData::LUCIDE_FILE_BOX,
        words: &[MappedWord {
            hanzi: "档案",
            pinyin: "dàng àn",
            gloss: "archive; records",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:folder-open",
        icon: IconData::LUCIDE_FOLDER_OPEN,
        words: &[MappedWord {
            hanzi: "展开",
            pinyin: "zhǎn kāi",
            gloss: "unfold; expand",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:laptop",
        icon: IconData::LUCIDE_LAPTOP,
        words: &[
            MappedWord {
                hanzi: "笔记本电脑",
                pinyin: "bǐ jì běn diàn nǎo",
                gloss: "laptop",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "电脑",
                pinyin: "diàn nǎo",
                gloss: "computer",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "计算机",
                pinyin: "jì suàn jī",
                gloss: "computer",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "手提电脑",
                pinyin: "shǒu tí diàn nǎo",
                gloss: "portable computer",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:tablet",
        icon: IconData::LUCIDE_TABLET,
        words: &[
            MappedWord {
                hanzi: "平板电脑",
                pinyin: "píng bǎn diàn nǎo",
                gloss: "tablet computer",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "触屏",
                pinyin: "chù píng",
                gloss: "touchscreen",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:monitor",
        icon: IconData::LUCIDE_MONITOR,
        words: &[
            MappedWord {
                hanzi: "显示器",
                pinyin: "xiǎn shì qì",
                gloss: "monitor",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "屏幕",
                pinyin: "píng mù",
                gloss: "screen",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "显示",
                pinyin: "xiǎn shì",
                gloss: "display",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "荧屏",
                pinyin: "yíng píng",
                gloss: "display screen",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:mouse",
        icon: IconData::LUCIDE_MOUSE,
        words: &[
            MappedWord {
                hanzi: "鼠标",
                pinyin: "shǔ biāo",
                gloss: "computer mouse",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "单击",
                pinyin: "dān jī",
                gloss: "single-click",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "双击",
                pinyin: "shuāng jī",
                gloss: "double-click",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "点击",
                pinyin: "diǎn jī",
                gloss: "click",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:printer",
        icon: IconData::LUCIDE_PRINTER,
        words: &[
            MappedWord {
                hanzi: "打印机",
                pinyin: "dǎ yìn jī",
                gloss: "printer",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "打印",
                pinyin: "dǎ yìn",
                gloss: "print",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "印刷",
                pinyin: "yìn shuā",
                gloss: "printing",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "印制",
                pinyin: "yìn zhì",
                gloss: "print",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:hard-drive",
        icon: IconData::LUCIDE_HARD_DRIVE,
        words: &[
            MappedWord {
                hanzi: "硬盘",
                pinyin: "yìng pán",
                gloss: "hard drive",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "存储",
                pinyin: "cún chǔ",
                gloss: "storage; store",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "容量",
                pinyin: "róng liàng",
                gloss: "capacity",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "硬磁盘",
                pinyin: "yìng cí pán",
                gloss: "hard disk",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:wifi",
        icon: IconData::LUCIDE_WIFI,
        words: &[
            MappedWord {
                hanzi: "无线网络",
                pinyin: "wú xiàn wǎng luò",
                gloss: "wireless network",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "上网",
                pinyin: "shàng wǎng",
                gloss: "go online",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "联网",
                pinyin: "lián wǎng",
                gloss: "connect to a network",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "无线",
                pinyin: "wú xiàn",
                gloss: "wireless",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:bluetooth",
        icon: IconData::LUCIDE_BLUETOOTH,
        words: &[
            MappedWord {
                hanzi: "蓝牙",
                pinyin: "lán yá",
                gloss: "Bluetooth",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "配对",
                pinyin: "pèi duì",
                gloss: "pair; match devices",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:usb",
        icon: IconData::LUCIDE_USB,
        words: &[
            MappedWord {
                hanzi: "通用串行总线",
                pinyin: "tōng yòng chuàn xíng zǒng xiàn",
                gloss: "universal serial bus; USB",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "数据线",
                pinyin: "shù jù xiàn",
                gloss: "data cable",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "接头",
                pinyin: "jiē tóu",
                gloss: "connector at the end of a cable",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:qr-code",
        icon: IconData::LUCIDE_QR_CODE,
        words: &[
            MappedWord {
                hanzi: "二维码",
                pinyin: "èr wéi mǎ",
                gloss: "QR code",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "扫码",
                pinyin: "sǎo mǎ",
                gloss: "scan a code",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:bot",
        icon: IconData::LUCIDE_BOT,
        words: &[
            MappedWord {
                hanzi: "机器人",
                pinyin: "jī qì rén",
                gloss: "robot",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "自动化",
                pinyin: "zì dòng huà",
                gloss: "automation",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "人工智能",
                pinyin: "rén gōng zhì néng",
                gloss: "artificial intelligence",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "机器人学",
                pinyin: "jī qì rén xué",
                gloss: "robotics",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:network",
        icon: IconData::LUCIDE_NETWORK,
        words: &[
            MappedWord {
                hanzi: "网络",
                pinyin: "wǎng luò",
                gloss: "network",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "节点",
                pinyin: "jié diǎn",
                gloss: "node",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "拓扑",
                pinyin: "tuò pū",
                gloss: "topology",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:tv",
        icon: IconData::LUCIDE_TV,
        words: &[
            MappedWord {
                hanzi: "电视",
                pinyin: "diàn shì",
                gloss: "television",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "电视机",
                pinyin: "diàn shì jī",
                gloss: "TV set",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "电视节目",
                pinyin: "diàn shì jié mù",
                gloss: "television programme",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:webcam",
        icon: IconData::LUCIDE_WEBCAM,
        words: &[
            MappedWord {
                hanzi: "摄像头",
                pinyin: "shè xiàng tóu",
                gloss: "webcam; camera",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "摄像",
                pinyin: "shè xiàng",
                gloss: "record video; film",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:fingerprint",
        icon: IconData::LUCIDE_FINGERPRINT,
        words: &[
            MappedWord {
                hanzi: "指纹",
                pinyin: "zhǐ wén",
                gloss: "fingerprint",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "指纹识别",
                pinyin: "zhǐ wén shí bié",
                gloss: "fingerprint recognition",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "生物识别",
                pinyin: "shēng wù shí bié",
                gloss: "biometric identification",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "指印",
                pinyin: "zhǐ yìn",
                gloss: "finger mark or thumbprint",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "手印",
                pinyin: "shǒu yìn",
                gloss: "fingerprint",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:power",
        icon: IconData::LUCIDE_POWER,
        words: &[
            MappedWord {
                hanzi: "电源",
                pinyin: "diàn yuán",
                gloss: "power supply",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "开机",
                pinyin: "kāi jī",
                gloss: "turn a device on",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "关机",
                pinyin: "guān jī",
                gloss: "turn a device off",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:archive",
        icon: IconData::LUCIDE_ARCHIVE,
        words: &[
            MappedWord {
                hanzi: "归档",
                pinyin: "guī dàng",
                gloss: "archive; file away",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "存档",
                pinyin: "cún dàng",
                gloss: "archive; keep on file",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "存放",
                pinyin: "cún fàng",
                gloss: "put away for storage",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:filter",
        icon: IconData::LUCIDE_FILTER,
        words: &[
            MappedWord {
                hanzi: "过滤器",
                pinyin: "guò lǜ qì",
                gloss: "filter",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "过滤",
                pinyin: "guò lǜ",
                gloss: "filter",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "筛选",
                pinyin: "shāi xuǎn",
                gloss: "screen; filter candidates",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:crop",
        icon: IconData::LUCIDE_CROP,
        words: &[
            MappedWord {
                hanzi: "裁剪",
                pinyin: "cái jiǎn",
                gloss: "crop; cut to shape",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "剪裁",
                pinyin: "jiǎn cái",
                gloss: "cut out; tailor",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "裁切",
                pinyin: "cái qiē",
                gloss: "crop or trim",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:signal",
        icon: IconData::LUCIDE_SIGNAL,
        words: &[
            MappedWord {
                hanzi: "信号",
                pinyin: "xìn hào",
                gloss: "signal",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "信号强度",
                pinyin: "xìn hào qiáng dù",
                gloss: "signal strength",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "接收",
                pinyin: "jiē shōu",
                gloss: "receive",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:binary",
        icon: IconData::LUCIDE_BINARY,
        words: &[
            MappedWord {
                hanzi: "二进制",
                pinyin: "èr jìn zhì",
                gloss: "binary system",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "位元",
                pinyin: "wèi yuán",
                gloss: "bit",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:undo",
        icon: IconData::LUCIDE_UNDO,
        words: &[
            MappedWord {
                hanzi: "撤销",
                pinyin: "chè xiāo",
                gloss: "undo; revoke",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "撤回",
                pinyin: "chè huí",
                gloss: "withdraw; retract",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:zoom-in",
        icon: IconData::LUCIDE_ZOOM_IN,
        words: &[
            MappedWord {
                hanzi: "放大",
                pinyin: "fàng dà",
                gloss: "enlarge; zoom in",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "放大镜",
                pinyin: "fàng dà jìng",
                gloss: "magnifying glass",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:zoom-out",
        icon: IconData::LUCIDE_ZOOM_OUT,
        words: &[
            MappedWord {
                hanzi: "缩小",
                pinyin: "suō xiǎo",
                gloss: "shrink; zoom out",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "缩放",
                pinyin: "suō fàng",
                gloss: "zoom; scale",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:recycle",
        icon: IconData::LUCIDE_RECYCLE,
        words: &[
            MappedWord {
                hanzi: "回收",
                pinyin: "huí shōu",
                gloss: "recycle; recover",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "循环利用",
                pinyin: "xún huán lì yòng",
                gloss: "recycle; reuse",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "循环使用",
                pinyin: "xún huán shǐ yòng",
                gloss: "reuse cyclically",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:lock",
        icon: IconData::LUCIDE_LOCK,
        words: &[MappedWord {
            hanzi: "挂锁",
            pinyin: "guà suǒ",
            gloss: "padlock",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:pager",
        icon: IconData::FONT_AWESOME_SOLID_PAGER,
        words: &[MappedWord {
            hanzi: "寻呼机",
            pinyin: "xún hū jī",
            gloss: "pager",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:walkie-talkie",
        icon: IconData::FONT_AWESOME_SOLID_WALKIE_TALKIE,
        words: &[MappedWord {
            hanzi: "对讲机",
            pinyin: "duì jiǎng jī",
            gloss: "walkie-talkie",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:vr-cardboard",
        icon: IconData::FONT_AWESOME_SOLID_VR_CARDBOARD,
        words: &[MappedWord {
            hanzi: "虚拟现实",
            pinyin: "xū nǐ xiàn shí",
            gloss: "virtual reality",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:satellite-dish",
        icon: IconData::FONT_AWESOME_SOLID_SATELLITE_DISH,
        words: &[MappedWord {
            hanzi: "天线",
            pinyin: "tiān xiàn",
            gloss: "antenna",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:car-battery",
        icon: IconData::FONT_AWESOME_SOLID_CAR_BATTERY,
        words: &[MappedWord {
            hanzi: "蓄电池",
            pinyin: "xù diàn chí",
            gloss: "storage battery",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:sim-card",
        icon: IconData::FONT_AWESOME_SOLID_SIM_CARD,
        words: &[MappedWord {
            hanzi: "手机卡",
            pinyin: "shǒu jī kǎ",
            gloss: "SIM card",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:sd-card",
        icon: IconData::FONT_AWESOME_SOLID_SD_CARD,
        words: &[
            MappedWord {
                hanzi: "存储卡",
                pinyin: "cún chǔ kǎ",
                gloss: "memory card",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "记忆卡",
                pinyin: "jì yì kǎ",
                gloss: "memory card",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "闪存",
                pinyin: "shǎn cún",
                gloss: "flash memory",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:memory",
        icon: IconData::FONT_AWESOME_SOLID_MEMORY,
        words: &[MappedWord {
            hanzi: "内存",
            pinyin: "nèi cún",
            gloss: "computer memory",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:file-export",
        icon: IconData::FONT_AWESOME_SOLID_FILE_EXPORT,
        words: &[MappedWord {
            hanzi: "导出",
            pinyin: "dǎo chū",
            gloss: "export file",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:file-import",
        icon: IconData::FONT_AWESOME_SOLID_FILE_IMPORT,
        words: &[MappedWord {
            hanzi: "导入",
            pinyin: "dǎo rù",
            gloss: "import file",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:code-branch",
        icon: IconData::FONT_AWESOME_SOLID_CODE_BRANCH,
        words: &[MappedWord {
            hanzi: "分支",
            pinyin: "fēn zhī",
            gloss: "code branch",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:code-commit",
        icon: IconData::FONT_AWESOME_SOLID_CODE_COMMIT,
        words: &[MappedWord {
            hanzi: "提交",
            pinyin: "tí jiāo",
            gloss: "commit",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:code-merge",
        icon: IconData::FONT_AWESOME_SOLID_CODE_MERGE,
        words: &[MappedWord {
            hanzi: "合并",
            pinyin: "hé bìng",
            gloss: "merge",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:satellite",
        icon: IconData::FONT_AWESOME_SOLID_SATELLITE,
        words: &[MappedWord {
            hanzi: "卫星",
            pinyin: "wèi xīng",
            gloss: "satellite",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:file-audio",
        icon: IconData::FONT_AWESOME_SOLID_FILE_AUDIO,
        words: &[
            MappedWord {
                hanzi: "音频文件",
                pinyin: "yīn pín wén jiàn",
                gloss: "audio file",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "音频",
                pinyin: "yīn pín",
                gloss: "audio",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:file-code",
        icon: IconData::FONT_AWESOME_SOLID_FILE_CODE,
        words: &[MappedWord {
            hanzi: "源代码",
            pinyin: "yuán dài mǎ",
            gloss: "source code",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:headset",
        icon: IconData::FONT_AWESOME_SOLID_HEADSET,
        words: &[
            MappedWord {
                hanzi: "客服",
                pinyin: "kè fú",
                gloss: "customer service",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "耳麦",
                pinyin: "ěr mài",
                gloss: "headphones or earphones",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:tower-cell",
        icon: IconData::FONT_AWESOME_SOLID_TOWER_CELL,
        words: &[MappedWord {
            hanzi: "基站",
            pinyin: "jī zhàn",
            gloss: "cell tower",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:barcode",
        icon: IconData::FONT_AWESOME_SOLID_BARCODE,
        words: &[
            MappedWord {
                hanzi: "条形码",
                pinyin: "tiáo xíng mǎ",
                gloss: "barcode",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "条码",
                pinyin: "tiáo mǎ",
                gloss: "barcode",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:ethernet",
        icon: IconData::FONT_AWESOME_SOLID_ETHERNET,
        words: &[MappedWord {
            hanzi: "以太网",
            pinyin: "yǐ tài wǎng",
            gloss: "Ethernet",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:compact-disc",
        icon: IconData::FONT_AWESOME_SOLID_COMPACT_DISC,
        words: &[MappedWord {
            hanzi: "激光唱片",
            pinyin: "jī guāng chàng piàn",
            gloss: "compact disc",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:floppy-disk",
        icon: IconData::FONT_AWESOME_SOLID_FLOPPY_DISK,
        words: &[MappedWord {
            hanzi: "软盘",
            pinyin: "ruǎn pán",
            gloss: "floppy disk",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:mobile-screen-button",
        icon: IconData::FONT_AWESOME_SOLID_MOBILE_SCREEN_BUTTON,
        words: &[MappedWord {
            hanzi: "触摸屏",
            pinyin: "chù mō píng",
            gloss: "touchscreen",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:file-excel",
        icon: IconData::FONT_AWESOME_SOLID_FILE_EXCEL,
        words: &[MappedWord {
            hanzi: "工作表",
            pinyin: "gōng zuò biǎo",
            gloss: "spreadsheet worksheet",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:file-powerpoint",
        icon: IconData::FONT_AWESOME_SOLID_FILE_POWERPOINT,
        words: &[MappedWord {
            hanzi: "幻灯片",
            pinyin: "huàn dēng piàn",
            gloss: "presentation slides",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:file-zipper",
        icon: IconData::FONT_AWESOME_SOLID_FILE_ZIPPER,
        words: &[MappedWord {
            hanzi: "压缩包",
            pinyin: "yā suō bāo",
            gloss: "compressed archive",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:shield-virus",
        icon: IconData::FONT_AWESOME_SOLID_SHIELD_VIRUS,
        words: &[MappedWord {
            hanzi: "杀毒",
            pinyin: "shā dú",
            gloss: "antivirus protection",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:code-fork",
        icon: IconData::FONT_AWESOME_SOLID_CODE_FORK,
        words: &[MappedWord {
            hanzi: "分叉",
            pinyin: "fēn chà",
            gloss: "fork",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bars-progress",
        icon: IconData::FONT_AWESOME_SOLID_BARS_PROGRESS,
        words: &[MappedWord {
            hanzi: "进度条",
            pinyin: "jìn dù tiáo",
            gloss: "progress bar",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:spinner",
        icon: IconData::FONT_AWESOME_SOLID_SPINNER,
        words: &[MappedWord {
            hanzi: "加载",
            pinyin: "jiā zài",
            gloss: "loading",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:gpu-card",
        icon: IconData::BOOTSTRAP_GPU_CARD,
        words: &[
            MappedWord {
                hanzi: "显卡",
                pinyin: "xiǎn kǎ",
                gloss: "graphics card",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "图形卡",
                pinyin: "tú xíng kǎ",
                gloss: "graphics card",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "bootstrap:motherboard",
        icon: IconData::BOOTSTRAP_MOTHERBOARD,
        words: &[
            MappedWord {
                hanzi: "主板",
                pinyin: "zhǔ bǎn",
                gloss: "motherboard",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "母板",
                pinyin: "mǔ bǎn",
                gloss: "motherboard",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "bootstrap:device-ssd",
        icon: IconData::BOOTSTRAP_DEVICE_SSD,
        words: &[MappedWord {
            hanzi: "固态硬盘",
            pinyin: "gù tài yìng pán",
            gloss: "solid state drive",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:usb-drive",
        icon: IconData::BOOTSTRAP_USB_DRIVE,
        words: &[MappedWord {
            hanzi: "闪存盘",
            pinyin: "shǎn cún pán",
            gloss: "flash drive",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:pc-display",
        icon: IconData::BOOTSTRAP_PC_DISPLAY,
        words: &[MappedWord {
            hanzi: "台式机",
            pinyin: "tái shì jī",
            gloss: "desktop computer",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:pc",
        icon: IconData::BOOTSTRAP_PC,
        words: &[MappedWord {
            hanzi: "机箱",
            pinyin: "jī xiāng",
            gloss: "computer case",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:modem",
        icon: IconData::BOOTSTRAP_MODEM,
        words: &[MappedWord {
            hanzi: "调制解调器",
            pinyin: "tiáo zhì jiě tiáo qì",
            gloss: "modem",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:wifi-off",
        icon: IconData::BOOTSTRAP_WIFI_OFF,
        words: &[MappedWord {
            hanzi: "断网",
            pinyin: "duàn wǎng",
            gloss: "disconnect network",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:file-earmark-diff",
        icon: IconData::BOOTSTRAP_FILE_EARMARK_DIFF,
        words: &[MappedWord {
            hanzi: "差异",
            pinyin: "chā yì",
            gloss: "difference",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:file-earmark-break",
        icon: IconData::BOOTSTRAP_FILE_EARMARK_BREAK,
        words: &[MappedWord {
            hanzi: "分页",
            pinyin: "fēn yè",
            gloss: "page break",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:terminal",
        icon: IconData::BOOTSTRAP_TERMINAL,
        words: &[MappedWord {
            hanzi: "命令行",
            pinyin: "mìng lìng háng",
            gloss: "command line",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:input-cursor-text",
        icon: IconData::BOOTSTRAP_INPUT_CURSOR_TEXT,
        words: &[MappedWord {
            hanzi: "光标",
            pinyin: "guāng biāo",
            gloss: "cursor",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:textarea-t",
        icon: IconData::BOOTSTRAP_TEXTAREA_T,
        words: &[MappedWord {
            hanzi: "文本框",
            pinyin: "wén běn kuàng",
            gloss: "text box",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:toggle-on",
        icon: IconData::BOOTSTRAP_TOGGLE_ON,
        words: &[MappedWord {
            hanzi: "开关",
            pinyin: "kāi guān",
            gloss: "toggle switch",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:sliders",
        icon: IconData::BOOTSTRAP_SLIDERS,
        words: &[
            MappedWord {
                hanzi: "调节",
                pinyin: "tiáo jié",
                gloss: "adjust",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "调整",
                pinyin: "tiáo zhěng",
                gloss: "adjust a setting",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "调控",
                pinyin: "tiáo kòng",
                gloss: "regulate or control",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "bootstrap:shift",
        icon: IconData::BOOTSTRAP_SHIFT,
        words: &[MappedWord {
            hanzi: "上档键",
            pinyin: "shàng dàng jiàn",
            gloss: "shift key",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:capslock",
        icon: IconData::BOOTSTRAP_CAPSLOCK,
        words: &[MappedWord {
            hanzi: "大写锁定",
            pinyin: "dà xiě suǒ dìng",
            gloss: "caps lock",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:cursor",
        icon: IconData::BOOTSTRAP_CURSOR,
        words: &[MappedWord {
            hanzi: "指针",
            pinyin: "zhǐ zhēn",
            gloss: "pointer",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:smartwatch",
        icon: IconData::BOOTSTRAP_SMARTWATCH,
        words: &[MappedWord {
            hanzi: "智能手表",
            pinyin: "zhì néng shǒu biǎo",
            gloss: "smartwatch",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:video-camera",
        icon: IconData::HEROICONS_OUTLINE_VIDEO_CAMERA,
        words: &[MappedWord {
            hanzi: "摄像机",
            pinyin: "shè xiàng jī",
            gloss: "video camera",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:aperture",
        icon: IconData::LUCIDE_APERTURE,
        words: &[MappedWord {
            hanzi: "光圈",
            pinyin: "guāng quān",
            gloss: "lens aperture",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:component",
        icon: IconData::LUCIDE_COMPONENT,
        words: &[MappedWord {
            hanzi: "组件",
            pinyin: "zǔ jiàn",
            gloss: "component",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:redo",
        icon: IconData::LUCIDE_REDO,
        words: &[MappedWord {
            hanzi: "重做",
            pinyin: "chóng zuò",
            gloss: "redo",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:vibrate",
        icon: IconData::LUCIDE_VIBRATE,
        words: &[MappedWord {
            hanzi: "振动",
            pinyin: "zhèn dòng",
            gloss: "vibrate",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:workflow-24",
        icon: IconData::OCTICONS_WORKFLOW_24,
        words: &[MappedWord {
            hanzi: "工作流程",
            pinyin: "gōng zuò liú chéng",
            gloss: "workflow",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-spreadsheet",
        icon: IconData::LUCIDE_FILE_SPREADSHEET,
        words: &[MappedWord {
            hanzi: "电子表格",
            pinyin: "diàn zǐ biǎo gé",
            gloss: "spreadsheet",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:microchip",
        icon: IconData::FONT_AWESOME_SOLID_MICROCHIP,
        words: &[MappedWord {
            hanzi: "集成电路",
            pinyin: "jí chéng diàn lù",
            gloss: "integrated circuit",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:fuel-pump-diesel",
        icon: IconData::BOOTSTRAP_FUEL_PUMP_DIESEL,
        words: &[MappedWord {
            hanzi: "柴油",
            pinyin: "chái yóu",
            gloss: "diesel fuel",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:contrast",
        icon: IconData::LUCIDE_CONTRAST,
        words: &[MappedWord {
            hanzi: "对比",
            pinyin: "duì bǐ",
            gloss: "contrast",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:delete",
        icon: IconData::LUCIDE_DELETE,
        words: &[
            MappedWord {
                hanzi: "删除",
                pinyin: "shān chú",
                gloss: "delete",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "删去",
                pinyin: "shān qù",
                gloss: "delete",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:expand",
        icon: IconData::LUCIDE_EXPAND,
        words: &[MappedWord {
            hanzi: "扩大",
            pinyin: "kuò dà",
            gloss: "enlarge",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:focus",
        icon: IconData::LUCIDE_FOCUS,
        words: &[MappedWord {
            hanzi: "调焦",
            pinyin: "tiáo jiāo",
            gloss: "adjust focus",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:grid",
        icon: IconData::LUCIDE_GRID,
        words: &[MappedWord {
            hanzi: "栅格",
            pinyin: "shān gé",
            gloss: "grid",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:import",
        icon: IconData::LUCIDE_IMPORT,
        words: &[MappedWord {
            hanzi: "传入",
            pinyin: "chuán rù",
            gloss: "transfer in",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:inspect",
        icon: IconData::LUCIDE_INSPECT,
        words: &[MappedWord {
            hanzi: "检视",
            pinyin: "jiǎn shì",
            gloss: "inspect",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:layout",
        icon: IconData::LUCIDE_LAYOUT,
        words: &[MappedWord {
            hanzi: "布局",
            pinyin: "bù jú",
            gloss: "layout",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:smartphone",
        icon: IconData::LUCIDE_SMARTPHONE,
        words: &[
            MappedWord {
                hanzi: "智能手机",
                pinyin: "zhì néng shǒu jī",
                gloss: "smartphone",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "手机",
                pinyin: "shǒu jī",
                gloss: "mobile phone",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:speaker",
        icon: IconData::LUCIDE_SPEAKER,
        words: &[
            MappedWord {
                hanzi: "扬声器",
                pinyin: "yáng shēng qì",
                gloss: "loudspeaker",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "音箱",
                pinyin: "yīn xiāng",
                gloss: "loudspeaker cabinet",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:verified",
        icon: IconData::LUCIDE_VERIFIED,
        words: &[MappedWord {
            hanzi: "无误",
            pinyin: "wú wù",
            gloss: "free from errors",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:blog",
        icon: IconData::FONT_AWESOME_SOLID_BLOG,
        words: &[MappedWord {
            hanzi: "网络日记",
            pinyin: "wǎng luò rì jì",
            gloss: "online diary",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:clone",
        icon: IconData::FONT_AWESOME_SOLID_CLONE,
        words: &[MappedWord {
            hanzi: "翻版",
            pinyin: "fān bǎn",
            gloss: "copy or replica",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:compress",
        icon: IconData::FONT_AWESOME_SOLID_COMPRESS,
        words: &[MappedWord {
            hanzi: "压紧",
            pinyin: "yā jǐn",
            gloss: "compress tightly",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:desktop",
        icon: IconData::FONT_AWESOME_SOLID_DESKTOP,
        words: &[MappedWord {
            hanzi: "台式电脑",
            pinyin: "tái shì diàn nǎo",
            gloss: "desktop computer",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:eject",
        icon: IconData::FONT_AWESOME_SOLID_EJECT,
        words: &[MappedWord {
            hanzi: "弹出",
            pinyin: "tán chū",
            gloss: "eject",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:sort",
        icon: IconData::FONT_AWESOME_SOLID_SORT,
        words: &[MappedWord {
            hanzi: "排序",
            pinyin: "pái xù",
            gloss: "sort into order",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:stack",
        icon: IconData::BOOTSTRAP_STACK,
        words: &[MappedWord {
            hanzi: "堆叠",
            pinyin: "duī dié",
            gloss: "stack",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:scan-face",
        icon: IconData::LUCIDE_SCAN_FACE,
        words: &[MappedWord {
            hanzi: "人脸识别",
            pinyin: "rén liǎn shí bié",
            gloss: "facial recognition",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:wrap-text",
        icon: IconData::LUCIDE_WRAP_TEXT,
        words: &[MappedWord {
            hanzi: "换行",
            pinyin: "huàn háng",
            gloss: "line wrap",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:server-crash",
        icon: IconData::LUCIDE_SERVER_CRASH,
        words: &[MappedWord {
            hanzi: "崩溃",
            pinyin: "bēng kuì",
            gloss: "crash",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:person-workspace",
        icon: IconData::BOOTSTRAP_PERSON_WORKSPACE,
        words: &[MappedWord {
            hanzi: "工作站",
            pinyin: "gōng zuò zhàn",
            gloss: "workstation",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:person-vcard",
        icon: IconData::BOOTSTRAP_PERSON_VCARD,
        words: &[MappedWord {
            hanzi: "名片",
            pinyin: "míng piàn",
            gloss: "contact card",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:incognito",
        icon: IconData::BOOTSTRAP_INCOGNITO,
        words: &[MappedWord {
            hanzi: "匿名",
            pinyin: "nì míng",
            gloss: "incognito",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:code-compare",
        icon: IconData::FONT_AWESOME_SOLID_CODE_COMPARE,
        words: &[MappedWord {
            hanzi: "比较",
            pinyin: "bǐ jiào",
            gloss: "compare",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:regex",
        icon: IconData::LUCIDE_REGEX,
        words: &[MappedWord {
            hanzi: "正则表达式",
            pinyin: "zhèng zé biǎo dá shì",
            gloss: "regular expression",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:file-terminal",
        icon: IconData::LUCIDE_FILE_TERMINAL,
        words: &[MappedWord {
            hanzi: "脚本",
            pinyin: "jiǎo běn",
            gloss: "script",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:folder-lock",
        icon: IconData::LUCIDE_FOLDER_LOCK,
        words: &[
            MappedWord {
                hanzi: "加密",
                pinyin: "jiā mì",
                gloss: "encrypt",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "保密",
                pinyin: "bǎo mì",
                gloss: "keep confidential",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:list-music",
        icon: IconData::LUCIDE_LIST_MUSIC,
        words: &[MappedWord {
            hanzi: "播放列表",
            pinyin: "bō fàng liè biǎo",
            gloss: "playlist",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:timer-reset",
        icon: IconData::LUCIDE_TIMER_RESET,
        words: &[MappedWord {
            hanzi: "重置",
            pinyin: "chóng zhì",
            gloss: "reset",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:archive-restore",
        icon: IconData::LUCIDE_ARCHIVE_RESTORE,
        words: &[MappedWord {
            hanzi: "还原",
            pinyin: "huán yuán",
            gloss: "restore",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-key",
        icon: IconData::LUCIDE_FILE_KEY,
        words: &[MappedWord {
            hanzi: "密钥",
            pinyin: "mì yào",
            gloss: "cryptographic key",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:unlink",
        icon: IconData::LUCIDE_UNLINK,
        words: &[MappedWord {
            hanzi: "断开",
            pinyin: "duàn kāi",
            gloss: "disconnect",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:external-link",
        icon: IconData::LUCIDE_EXTERNAL_LINK,
        words: &[MappedWord {
            hanzi: "外部链接",
            pinyin: "wài bù liàn jiē",
            gloss: "external link",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:layout-dashboard",
        icon: IconData::LUCIDE_LAYOUT_DASHBOARD,
        words: &[MappedWord {
            hanzi: "仪表板",
            pinyin: "yí biǎo bǎn",
            gloss: "dashboard",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:layout-template",
        icon: IconData::LUCIDE_LAYOUT_TEMPLATE,
        words: &[MappedWord {
            hanzi: "模板",
            pinyin: "mú bǎn",
            gloss: "template",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:sidebar",
        icon: IconData::LUCIDE_SIDEBAR,
        words: &[MappedWord {
            hanzi: "侧边栏",
            pinyin: "cè biān lán",
            gloss: "sidebar",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:calendar-clock",
        icon: IconData::LUCIDE_CALENDAR_CLOCK,
        words: &[MappedWord {
            hanzi: "预约",
            pinyin: "yù yuē",
            gloss: "appointment",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:bell-ring",
        icon: IconData::LUCIDE_BELL_RING,
        words: &[MappedWord {
            hanzi: "响铃",
            pinyin: "xiǎng líng",
            gloss: "ring a bell",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:cloud-off",
        icon: IconData::LUCIDE_CLOUD_OFF,
        words: &[MappedWord {
            hanzi: "离线",
            pinyin: "lí xiàn",
            gloss: "offline",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:cast",
        icon: IconData::LUCIDE_CAST,
        words: &[MappedWord {
            hanzi: "投屏",
            pinyin: "tóu píng",
            gloss: "cast a screen",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:server-off",
        icon: IconData::LUCIDE_SERVER_OFF,
        words: &[MappedWord {
            hanzi: "停机",
            pinyin: "tíng jī",
            gloss: "shut down a server",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:fold-16",
        icon: IconData::OCTICONS_FOLD_16,
        words: &[MappedWord {
            hanzi: "折叠",
            pinyin: "zhé dié",
            gloss: "fold",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bars",
        icon: IconData::FONT_AWESOME_SOLID_BARS,
        words: &[MappedWord {
            hanzi: "菜单",
            pinyin: "cài dān",
            gloss: "menu of available options",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:apps-16",
        icon: IconData::OCTICONS_APPS_16,
        words: &[
            MappedWord {
                hanzi: "应用",
                pinyin: "yìng yòng",
                gloss: "app",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "应用程序",
                pinyin: "yìng yòng chéng xù",
                gloss: "application program",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "应用软件",
                pinyin: "yìng yòng ruǎn jiàn",
                gloss: "software for a user task",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "bootstrap:earbuds",
        icon: IconData::BOOTSTRAP_EARBUDS,
        words: &[MappedWord {
            hanzi: "耳塞",
            pinyin: "ěr sāi",
            gloss: "earphone worn inside the ear",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:router",
        icon: IconData::BOOTSTRAP_ROUTER,
        words: &[MappedWord {
            hanzi: "路由器",
            pinyin: "lù yóu qì",
            gloss: "network router",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:music-player",
        icon: IconData::BOOTSTRAP_MUSIC_PLAYER,
        words: &[
            MappedWord {
                hanzi: "播放器",
                pinyin: "bō fàng qì",
                gloss: "device for playing recorded media",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "播放机",
                pinyin: "bō fàng jī",
                gloss: "audio player",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "随身听",
                pinyin: "suí shēn tīng",
                gloss: "portable personal audio player",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "bootstrap:easel-3",
        icon: IconData::BOOTSTRAP_EASEL_3,
        words: &[MappedWord {
            hanzi: "银幕",
            pinyin: "yín mù",
            gloss: "movie projection screen",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:zap-off",
        icon: IconData::LUCIDE_ZAP_OFF,
        words: &[MappedWord {
            hanzi: "断电",
            pinyin: "duàn diàn",
            gloss: "power cut",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:border-outer",
        icon: IconData::BOOTSTRAP_BORDER_OUTER,
        words: &[MappedWord {
            hanzi: "边框",
            pinyin: "biān kuàng",
            gloss: "border or frame",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:usb-c",
        icon: IconData::BOOTSTRAP_USB_C,
        words: &[MappedWord {
            hanzi: "接口",
            pinyin: "jiē kǒu",
            gloss: "connector port",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:monitor-speaker",
        icon: IconData::LUCIDE_MONITOR_SPEAKER,
        words: &[MappedWord {
            hanzi: "音响设备",
            pinyin: "yīn xiǎng shè bèi",
            gloss: "audio equipment",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:browser-24",
        icon: IconData::OCTICONS_BROWSER_24,
        words: &[MappedWord {
            hanzi: "浏览器",
            pinyin: "liú lǎn qì",
            gloss: "web browser",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:mirror-24",
        icon: IconData::OCTICONS_MIRROR_24,
        words: &[MappedWord {
            hanzi: "镜像",
            pinyin: "jìng xiàng",
            gloss: "mirror image",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:laptop-code",
        icon: IconData::FONT_AWESOME_SOLID_LAPTOP_CODE,
        words: &[MappedWord {
            hanzi: "程序员",
            pinyin: "chéng xù yuán",
            gloss: "programmer",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:database",
        icon: IconData::FONT_AWESOME_SOLID_DATABASE,
        words: &[MappedWord {
            hanzi: "数据库",
            pinyin: "shù jù kù",
            gloss: "database",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:display",
        icon: IconData::FONT_AWESOME_SOLID_DISPLAY,
        words: &[MappedWord {
            hanzi: "台式机",
            pinyin: "tái shì jī",
            gloss: "desktop computer",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:hard-drive",
        icon: IconData::FONT_AWESOME_SOLID_HARD_DRIVE,
        words: &[MappedWord {
            hanzi: "硬盘",
            pinyin: "yìng pán",
            gloss: "hard drive",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:headphones",
        icon: IconData::FONT_AWESOME_SOLID_HEADPHONES,
        words: &[MappedWord {
            hanzi: "耳机",
            pinyin: "ěr jī",
            gloss: "earphones; headphones",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:keyboard",
        icon: IconData::FONT_AWESOME_SOLID_KEYBOARD,
        words: &[MappedWord {
            hanzi: "键盘",
            pinyin: "jiàn pán",
            gloss: "keyboard",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:laptop",
        icon: IconData::FONT_AWESOME_SOLID_LAPTOP,
        words: &[MappedWord {
            hanzi: "笔记本电脑",
            pinyin: "bǐ jì běn diàn nǎo",
            gloss: "laptop",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:tablet",
        icon: IconData::FONT_AWESOME_SOLID_TABLET,
        words: &[MappedWord {
            hanzi: "平板电脑",
            pinyin: "píng bǎn diàn nǎo",
            gloss: "tablet computer",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:tv",
        icon: IconData::FONT_AWESOME_SOLID_TV,
        words: &[MappedWord {
            hanzi: "电视机",
            pinyin: "diàn shì jī",
            gloss: "TV set",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:window-minimize",
        icon: IconData::FONT_AWESOME_SOLID_WINDOW_MINIMIZE,
        words: &[MappedWord {
            hanzi: "最小化",
            pinyin: "zuì xiǎo huà",
            gloss: "minimize a window",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-audio",
        icon: IconData::LUCIDE_FILE_AUDIO,
        words: &[MappedWord {
            hanzi: "音频",
            pinyin: "yīn pín",
            gloss: "audio",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:git-branch",
        icon: IconData::LUCIDE_GIT_BRANCH,
        words: &[MappedWord {
            hanzi: "分支",
            pinyin: "fēn zhī",
            gloss: "branch",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:git-merge",
        icon: IconData::LUCIDE_GIT_MERGE,
        words: &[MappedWord {
            hanzi: "合并",
            pinyin: "hé bìng",
            gloss: "merge",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:git-fork",
        icon: IconData::LUCIDE_GIT_FORK,
        words: &[MappedWord {
            hanzi: "分叉",
            pinyin: "fēn chà",
            gloss: "fork",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:smartphone-charging",
        icon: IconData::LUCIDE_SMARTPHONE_CHARGING,
        words: &[MappedWord {
            hanzi: "充电",
            pinyin: "chōng diàn",
            gloss: "charge a battery",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:sheet",
        icon: IconData::LUCIDE_SHEET,
        words: &[MappedWord {
            hanzi: "电子表格",
            pinyin: "diàn zǐ biǎo gé",
            gloss: "spreadsheet",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:joystick",
        icon: IconData::BOOTSTRAP_JOYSTICK,
        words: &[MappedWord {
            hanzi: "操纵杆",
            pinyin: "cāo zòng gǎn",
            gloss: "joystick",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:headset-vr",
        icon: IconData::BOOTSTRAP_HEADSET_VR,
        words: &[MappedWord {
            hanzi: "虚拟现实",
            pinyin: "xū nǐ xiàn shí",
            gloss: "virtual reality",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:modem-fill",
        icon: IconData::BOOTSTRAP_MODEM_FILL,
        words: &[MappedWord {
            hanzi: "调制解调器",
            pinyin: "tiáo zhì jiě tiáo qì",
            gloss: "modem",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:motherboard-fill",
        icon: IconData::BOOTSTRAP_MOTHERBOARD_FILL,
        words: &[MappedWord {
            hanzi: "主板",
            pinyin: "zhǔ bǎn",
            gloss: "motherboard",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:sd-card",
        icon: IconData::BOOTSTRAP_SD_CARD,
        words: &[MappedWord {
            hanzi: "存储卡",
            pinyin: "cún chǔ kǎ",
            gloss: "memory card",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:sim",
        icon: IconData::BOOTSTRAP_SIM,
        words: &[MappedWord {
            hanzi: "电话卡",
            pinyin: "diàn huà kǎ",
            gloss: "SIM card",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:router-fill",
        icon: IconData::BOOTSTRAP_ROUTER_FILL,
        words: &[MappedWord {
            hanzi: "路由器",
            pinyin: "lù yóu qì",
            gloss: "router",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:projector-fill",
        icon: IconData::BOOTSTRAP_PROJECTOR_FILL,
        words: &[MappedWord {
            hanzi: "投影仪",
            pinyin: "tóu yǐng yí",
            gloss: "projector",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:vinyl-fill",
        icon: IconData::BOOTSTRAP_VINYL_FILL,
        words: &[MappedWord {
            hanzi: "唱片",
            pinyin: "chàng piàn",
            gloss: "record",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:layer-group",
        icon: IconData::FONT_AWESOME_SOLID_LAYER_GROUP,
        words: &[MappedWord {
            hanzi: "图层",
            pinyin: "tú céng",
            gloss: "layers",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:mobile-retro",
        icon: IconData::FONT_AWESOME_SOLID_MOBILE_RETRO,
        words: &[MappedWord {
            hanzi: "手机",
            pinyin: "shǒu jī",
            gloss: "mobile phone",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:network-wired",
        icon: IconData::FONT_AWESOME_SOLID_NETWORK_WIRED,
        words: &[MappedWord {
            hanzi: "局域网",
            pinyin: "jú yù wǎng",
            gloss: "local area network",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:print",
        icon: IconData::FONT_AWESOME_SOLID_PRINT,
        words: &[MappedWord {
            hanzi: "打印",
            pinyin: "dǎ yìn",
            gloss: "print",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:qrcode",
        icon: IconData::FONT_AWESOME_SOLID_QRCODE,
        words: &[MappedWord {
            hanzi: "二维码",
            pinyin: "èr wéi mǎ",
            gloss: "QR code",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:headset",
        icon: IconData::BOOTSTRAP_HEADSET,
        words: &[MappedWord {
            hanzi: "耳麦",
            pinyin: "ěr mài",
            gloss: "headphones or earphones",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:keyboard",
        icon: IconData::BOOTSTRAP_KEYBOARD,
        words: &[MappedWord {
            hanzi: "键盘",
            pinyin: "jiàn pán",
            gloss: "keyboard",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:laptop",
        icon: IconData::BOOTSTRAP_LAPTOP,
        words: &[MappedWord {
            hanzi: "笔记本电脑",
            pinyin: "bǐ jì běn diàn nǎo",
            gloss: "laptop",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:memory",
        icon: IconData::BOOTSTRAP_MEMORY,
        words: &[MappedWord {
            hanzi: "内存",
            pinyin: "nèi cún",
            gloss: "computer memory",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:mouse",
        icon: IconData::BOOTSTRAP_MOUSE,
        words: &[MappedWord {
            hanzi: "鼠标",
            pinyin: "shǔ biāo",
            gloss: "computer mouse",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:plug",
        icon: IconData::BOOTSTRAP_PLUG,
        words: &[MappedWord {
            hanzi: "插头",
            pinyin: "chā tóu",
            gloss: "electrical plug",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:printer",
        icon: IconData::BOOTSTRAP_PRINTER,
        words: &[MappedWord {
            hanzi: "打印机",
            pinyin: "dǎ yìn jī",
            gloss: "printer",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:speaker",
        icon: IconData::BOOTSTRAP_SPEAKER,
        words: &[MappedWord {
            hanzi: "扬声器",
            pinyin: "yáng shēng qì",
            gloss: "loudspeaker",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:computer-mouse",
        icon: IconData::FONT_AWESOME_SOLID_COMPUTER_MOUSE,
        words: &[MappedWord {
            hanzi: "鼠标",
            pinyin: "shǔ biāo",
            gloss: "computer mouse",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:fingerprint",
        icon: IconData::FONT_AWESOME_SOLID_FINGERPRINT,
        words: &[MappedWord {
            hanzi: "指纹",
            pinyin: "zhǐ wén",
            gloss: "fingerprint",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:robot",
        icon: IconData::FONT_AWESOME_SOLID_ROBOT,
        words: &[MappedWord {
            hanzi: "机器人",
            pinyin: "jī qì rén",
            gloss: "robot",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:plug",
        icon: IconData::FONT_AWESOME_SOLID_PLUG,
        words: &[MappedWord {
            hanzi: "插头",
            pinyin: "chā tóu",
            gloss: "electrical plug",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:lock",
        icon: IconData::FONT_AWESOME_SOLID_LOCK,
        words: &[MappedWord {
            hanzi: "挂锁",
            pinyin: "guà suǒ",
            gloss: "padlock",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:mobile",
        icon: IconData::FONT_AWESOME_SOLID_MOBILE,
        words: &[MappedWord {
            hanzi: "手机",
            pinyin: "shǒu jī",
            gloss: "mobile phone",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:qr-code-scan",
        icon: IconData::BOOTSTRAP_QR_CODE_SCAN,
        words: &[MappedWord {
            hanzi: "扫码",
            pinyin: "sǎo mǎ",
            gloss: "scan a QR code",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:wifi-off",
        icon: IconData::LUCIDE_WIFI_OFF,
        words: &[MappedWord {
            hanzi: "断网",
            pinyin: "duàn wǎng",
            gloss: "network disconnection",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:camera-retro",
        icon: IconData::FONT_AWESOME_SOLID_CAMERA_RETRO,
        words: &[MappedWord {
            hanzi: "照相机",
            pinyin: "zhào xiàng jī",
            gloss: "camera",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:folder-open",
        icon: IconData::FONT_AWESOME_SOLID_FOLDER_OPEN,
        words: &[MappedWord {
            hanzi: "文件夹",
            pinyin: "wén jiàn jiā",
            gloss: "folder",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:usb-drive-fill",
        icon: IconData::BOOTSTRAP_USB_DRIVE_FILL,
        words: &[MappedWord {
            hanzi: "优盘",
            pinyin: "yōu pán",
            gloss: "USB flash drive",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:laptop-file",
        icon: IconData::FONT_AWESOME_SOLID_LAPTOP_FILE,
        words: &[MappedWord {
            hanzi: "电子文件",
            pinyin: "diàn zǐ wén jiàn",
            gloss: "electronic document",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:paste",
        icon: IconData::FONT_AWESOME_SOLID_PASTE,
        words: &[MappedWord {
            hanzi: "粘贴",
            pinyin: "zhān tiē",
            gloss: "paste",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:pc-display-horizontal",
        icon: IconData::BOOTSTRAP_PC_DISPLAY_HORIZONTAL,
        words: &[MappedWord {
            hanzi: "台式机",
            pinyin: "tái shì jī",
            gloss: "desktop computer",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:phone-vibrate",
        icon: IconData::BOOTSTRAP_PHONE_VIBRATE,
        words: &[MappedWord {
            hanzi: "振动",
            pinyin: "zhèn dòng",
            gloss: "vibration",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:usb-plug",
        icon: IconData::BOOTSTRAP_USB_PLUG,
        words: &[MappedWord {
            hanzi: "插头",
            pinyin: "chā tóu",
            gloss: "plug",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:webcam",
        icon: IconData::BOOTSTRAP_WEBCAM,
        words: &[MappedWord {
            hanzi: "摄像头",
            pinyin: "shè xiàng tóu",
            gloss: "camera",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:window-split",
        icon: IconData::BOOTSTRAP_WINDOW_SPLIT,
        words: &[MappedWord {
            hanzi: "分屏",
            pinyin: "fēn píng",
            gloss: "split screen",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:battery-charging",
        icon: IconData::LUCIDE_BATTERY_CHARGING,
        words: &[MappedWord {
            hanzi: "充电",
            pinyin: "chōng diàn",
            gloss: "charging a battery",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:file-archive",
        icon: IconData::LUCIDE_FILE_ARCHIVE,
        words: &[MappedWord {
            hanzi: "压缩",
            pinyin: "yā suō",
            gloss: "compress files",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-image",
        icon: IconData::LUCIDE_FILE_IMAGE,
        words: &[MappedWord {
            hanzi: "图片",
            pinyin: "tú piàn",
            gloss: "picture",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:file-code",
        icon: IconData::LUCIDE_FILE_CODE,
        words: &[MappedWord {
            hanzi: "源代码",
            pinyin: "yuán dài mǎ",
            gloss: "source code",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-video",
        icon: IconData::LUCIDE_FILE_VIDEO,
        words: &[MappedWord {
            hanzi: "视频",
            pinyin: "shì pín",
            gloss: "video",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-search",
        icon: IconData::LUCIDE_FILE_SEARCH,
        words: &[MappedWord {
            hanzi: "检索",
            pinyin: "jiǎn suǒ",
            gloss: "retrieve information",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:folder-tree",
        icon: IconData::LUCIDE_FOLDER_TREE,
        words: &[MappedWord {
            hanzi: "目录",
            pinyin: "mù lù",
            gloss: "computer directory",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:folder-archive",
        icon: IconData::LUCIDE_FOLDER_ARCHIVE,
        words: &[MappedWord {
            hanzi: "归档",
            pinyin: "guī dàng",
            gloss: "archive files",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:folder-key",
        icon: IconData::LUCIDE_FOLDER_KEY,
        words: &[MappedWord {
            hanzi: "加密",
            pinyin: "jiā mì",
            gloss: "encrypt files",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:screen-share",
        icon: IconData::LUCIDE_SCREEN_SHARE,
        words: &[MappedWord {
            hanzi: "共享",
            pinyin: "gòng xiǎng",
            gloss: "share",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:journal-code",
        icon: IconData::BOOTSTRAP_JOURNAL_CODE,
        words: &[MappedWord {
            hanzi: "代码",
            pinyin: "dài mǎ",
            gloss: "computer code",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:window-stack",
        icon: IconData::BOOTSTRAP_WINDOW_STACK,
        words: &[MappedWord {
            hanzi: "窗口",
            pinyin: "chuāng kǒu",
            gloss: "computer window",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:object-group",
        icon: IconData::FONT_AWESOME_SOLID_OBJECT_GROUP,
        words: &[MappedWord {
            hanzi: "组合",
            pinyin: "zǔ hé",
            gloss: "combine",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:camera",
        icon: IconData::HEROICONS_OUTLINE_CAMERA,
        words: &[MappedWord {
            hanzi: "照相机",
            pinyin: "zhào xiàng jī",
            gloss: "camera",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:circle-stack",
        icon: IconData::HEROICONS_OUTLINE_CIRCLE_STACK,
        words: &[MappedWord {
            hanzi: "数据库",
            pinyin: "shù jù kù",
            gloss: "database",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:computer-desktop",
        icon: IconData::HEROICONS_OUTLINE_COMPUTER_DESKTOP,
        words: &[MappedWord {
            hanzi: "台式电脑",
            pinyin: "tái shì diàn nǎo",
            gloss: "desktop computer",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:cpu-chip",
        icon: IconData::HEROICONS_OUTLINE_CPU_CHIP,
        words: &[MappedWord {
            hanzi: "芯片",
            pinyin: "xīn piàn",
            gloss: "chip",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:film",
        icon: IconData::HEROICONS_OUTLINE_FILM,
        words: &[MappedWord {
            hanzi: "胶片",
            pinyin: "jiāo piàn",
            gloss: "film",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:qr-code",
        icon: IconData::HEROICONS_OUTLINE_QR_CODE,
        words: &[MappedWord {
            hanzi: "二维码",
            pinyin: "èr wéi mǎ",
            gloss: "QR code",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:radio",
        icon: IconData::HEROICONS_OUTLINE_RADIO,
        words: &[MappedWord {
            hanzi: "收音机",
            pinyin: "shōu yīn jī",
            gloss: "radio receiver",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:hubot-24",
        icon: IconData::OCTICONS_HUBOT_24,
        words: &[MappedWord {
            hanzi: "机器人",
            pinyin: "jī qì rén",
            gloss: "robot",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:gamepad-2",
        icon: IconData::LUCIDE_GAMEPAD_2,
        words: &[MappedWord {
            hanzi: "游戏手柄",
            pinyin: "yóu xì shǒu bǐng",
            gloss: "game controller",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:power-off",
        icon: IconData::LUCIDE_POWER_OFF,
        words: &[MappedWord {
            hanzi: "关机",
            pinyin: "guān jī",
            gloss: "switch off",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:hdd-rack",
        icon: IconData::BOOTSTRAP_HDD_RACK,
        words: &[MappedWord {
            hanzi: "服务器",
            pinyin: "fú wù qì",
            gloss: "server",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-lock",
        icon: IconData::LUCIDE_FILE_LOCK,
        words: &[MappedWord {
            hanzi: "加密",
            pinyin: "jiā mì",
            gloss: "encrypt",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:align-center",
        icon: IconData::FONT_AWESOME_SOLID_ALIGN_CENTER,
        words: &[MappedWord {
            hanzi: "居中",
            pinyin: "jū zhōng",
            gloss: "centre alignment",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:arrow-down-1-9",
        icon: IconData::FONT_AWESOME_SOLID_ARROW_DOWN_1_9,
        words: &[MappedWord {
            hanzi: "升序",
            pinyin: "shēng xù",
            gloss: "ascending order",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:arrow-down-9-1",
        icon: IconData::FONT_AWESOME_SOLID_ARROW_DOWN_9_1,
        words: &[MappedWord {
            hanzi: "降序",
            pinyin: "jiàng xù",
            gloss: "descending order",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:battery-empty",
        icon: IconData::FONT_AWESOME_SOLID_BATTERY_EMPTY,
        words: &[MappedWord {
            hanzi: "没电",
            pinyin: "méi diàn",
            gloss: "out of power",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:file-image",
        icon: IconData::FONT_AWESOME_SOLID_FILE_IMAGE,
        words: &[MappedWord {
            hanzi: "图片",
            pinyin: "tú piàn",
            gloss: "image file",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:file-video",
        icon: IconData::FONT_AWESOME_SOLID_FILE_VIDEO,
        words: &[MappedWord {
            hanzi: "视频",
            pinyin: "shì pín",
            gloss: "video file",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:photo-film",
        icon: IconData::FONT_AWESOME_SOLID_PHOTO_FILM,
        words: &[MappedWord {
            hanzi: "多媒体",
            pinyin: "duō méi tǐ",
            gloss: "multimedia",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-scan",
        icon: IconData::LUCIDE_FILE_SCAN,
        words: &[MappedWord {
            hanzi: "扫描",
            pinyin: "sǎo miáo",
            gloss: "scan document",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:folder-search",
        icon: IconData::LUCIDE_FOLDER_SEARCH,
        words: &[MappedWord {
            hanzi: "查找",
            pinyin: "chá zhǎo",
            gloss: "search folder",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:link-2-off",
        icon: IconData::LUCIDE_LINK_2_OFF,
        words: &[MappedWord {
            hanzi: "断开",
            pinyin: "duàn kāi",
            gloss: "disconnect",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:switch-camera",
        icon: IconData::LUCIDE_SWITCH_CAMERA,
        words: &[MappedWord {
            hanzi: "切换",
            pinyin: "qiē huàn",
            gloss: "switch camera",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:camera-reels",
        icon: IconData::BOOTSTRAP_CAMERA_REELS,
        words: &[MappedWord {
            hanzi: "摄影机",
            pinyin: "shè yǐng jī",
            gloss: "movie camera",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:hdmi",
        icon: IconData::BOOTSTRAP_HDMI,
        words: &[MappedWord {
            hanzi: "接口",
            pinyin: "jiē kǒu",
            gloss: "connector port",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:usb-symbol",
        icon: IconData::BOOTSTRAP_USB_SYMBOL,
        words: &[MappedWord {
            hanzi: "通用串行总线",
            pinyin: "tōng yòng chuàn xíng zǒng xiàn",
            gloss: "universal serial bus",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:document-duplicate",
        icon: IconData::HEROICONS_OUTLINE_DOCUMENT_DUPLICATE,
        words: &[MappedWord {
            hanzi: "副本",
            pinyin: "fù běn",
            gloss: "duplicate copy",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:speaker-x-mark",
        icon: IconData::HEROICONS_OUTLINE_SPEAKER_X_MARK,
        words: &[MappedWord {
            hanzi: "静音",
            pinyin: "jìng yīn",
            gloss: "mute",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:command-line",
        icon: IconData::HEROICONS_OUTLINE_COMMAND_LINE,
        words: &[MappedWord {
            hanzi: "命令行",
            pinyin: "mìng lìng háng",
            gloss: "command line",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:file-zip-24",
        icon: IconData::OCTICONS_FILE_ZIP_24,
        words: &[MappedWord {
            hanzi: "压缩包",
            pinyin: "yā suō bāo",
            gloss: "compressed archive",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:file-binary-24",
        icon: IconData::OCTICONS_FILE_BINARY_24,
        words: &[MappedWord {
            hanzi: "二进制",
            pinyin: "èr jìn zhì",
            gloss: "binary notation",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:file-media-24",
        icon: IconData::OCTICONS_FILE_MEDIA_24,
        words: &[MappedWord {
            hanzi: "多媒体",
            pinyin: "duō méi tǐ",
            gloss: "multimedia",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:chart-gantt",
        icon: IconData::FONT_AWESOME_SOLID_CHART_GANTT,
        words: &[MappedWord {
            hanzi: "进度表",
            pinyin: "jìn dù biǎo",
            gloss: "progress chart",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:house-signal",
        icon: IconData::FONT_AWESOME_SOLID_HOUSE_SIGNAL,
        words: &[MappedWord {
            hanzi: "无线网络",
            pinyin: "wú xiàn wǎng luò",
            gloss: "wireless network",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-warning",
        icon: IconData::LUCIDE_FILE_WARNING,
        words: &[MappedWord {
            hanzi: "警告",
            pinyin: "jǐng gào",
            gloss: "warning",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:folders",
        icon: IconData::LUCIDE_FOLDERS,
        words: &[MappedWord {
            hanzi: "文件夹",
            pinyin: "wén jiàn jiā",
            gloss: "folders",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:lasso-select",
        icon: IconData::LUCIDE_LASSO_SELECT,
        words: &[MappedWord {
            hanzi: "套索",
            pinyin: "tào suǒ",
            gloss: "lasso",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:mouse-pointer",
        icon: IconData::LUCIDE_MOUSE_POINTER,
        words: &[MappedWord {
            hanzi: "光标",
            pinyin: "guāng biāo",
            gloss: "cursor",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:volume-x",
        icon: IconData::LUCIDE_VOLUME_X,
        words: &[MappedWord {
            hanzi: "静音",
            pinyin: "jìng yīn",
            gloss: "mute",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:microphone-lines",
        icon: IconData::FONT_AWESOME_SOLID_MICROPHONE_LINES,
        words: &[MappedWord {
            hanzi: "话筒",
            pinyin: "huà tǒng",
            gloss: "microphone",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:table-columns",
        icon: IconData::FONT_AWESOME_SOLID_TABLE_COLUMNS,
        words: &[MappedWord {
            hanzi: "栏",
            pinyin: "lán",
            gloss: "column (of data)",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:table-cells",
        icon: IconData::FONT_AWESOME_SOLID_TABLE_CELLS,
        words: &[MappedWord {
            hanzi: "表格",
            pinyin: "biǎo gé",
            gloss: "table",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:sliders",
        icon: IconData::FONT_AWESOME_SOLID_SLIDERS,
        words: &[MappedWord {
            hanzi: "滑块",
            pinyin: "huá kuài",
            gloss: "slider",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:unlock-keyhole",
        icon: IconData::FONT_AWESOME_SOLID_UNLOCK_KEYHOLE,
        words: &[MappedWord {
            hanzi: "解锁",
            pinyin: "jiě suǒ",
            gloss: "unlock",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:power-off",
        icon: IconData::FONT_AWESOME_SOLID_POWER_OFF,
        words: &[MappedWord {
            hanzi: "电源",
            pinyin: "diàn yuán",
            gloss: "electric power source",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:magnifying-glass-plus",
        icon: IconData::FONT_AWESOME_SOLID_MAGNIFYING_GLASS_PLUS,
        words: &[MappedWord {
            hanzi: "放大",
            pinyin: "fàng dà",
            gloss: "zoom in",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:magnifying-glass-minus",
        icon: IconData::FONT_AWESOME_SOLID_MAGNIFYING_GLASS_MINUS,
        words: &[MappedWord {
            hanzi: "缩小",
            pinyin: "suō xiǎo",
            gloss: "zoom out",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bell-slash",
        icon: IconData::FONT_AWESOME_SOLID_BELL_SLASH,
        words: &[MappedWord {
            hanzi: "静音",
            pinyin: "jìng yīn",
            gloss: "mute",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:computer",
        icon: IconData::FONT_AWESOME_SOLID_COMPUTER,
        words: &[MappedWord {
            hanzi: "电脑",
            pinyin: "diàn nǎo",
            gloss: "computer",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:copy",
        icon: IconData::FONT_AWESOME_SOLID_COPY,
        words: &[MappedWord {
            hanzi: "复制",
            pinyin: "fù zhì",
            gloss: "copy",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:eye-slash",
        icon: IconData::FONT_AWESOME_SOLID_EYE_SLASH,
        words: &[MappedWord {
            hanzi: "隐藏",
            pinyin: "yǐn cáng",
            gloss: "hide",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:images",
        icon: IconData::FONT_AWESOME_SOLID_IMAGES,
        words: &[MappedWord {
            hanzi: "图片",
            pinyin: "tú piàn",
            gloss: "pictures",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:link-slash",
        icon: IconData::FONT_AWESOME_SOLID_LINK_SLASH,
        words: &[MappedWord {
            hanzi: "断开",
            pinyin: "duàn kāi",
            gloss: "disconnect",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-symlink",
        icon: IconData::LUCIDE_FILE_SYMLINK,
        words: &[MappedWord {
            hanzi: "快捷方式",
            pinyin: "kuài jié fāng shì",
            gloss: "computer shortcut",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:folder-search-2",
        icon: IconData::LUCIDE_FOLDER_SEARCH_2,
        words: &[MappedWord {
            hanzi: "查找",
            pinyin: "chá zhǎo",
            gloss: "search",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:device-hdd",
        icon: IconData::BOOTSTRAP_DEVICE_HDD,
        words: &[MappedWord {
            hanzi: "硬盘",
            pinyin: "yìng pán",
            gloss: "hard disk",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:file-audio-2",
        icon: IconData::LUCIDE_FILE_AUDIO_2,
        words: &[MappedWord {
            hanzi: "音频",
            pinyin: "yīn pín",
            gloss: "audio",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-video-2",
        icon: IconData::LUCIDE_FILE_VIDEO_2,
        words: &[MappedWord {
            hanzi: "视频",
            pinyin: "shì pín",
            gloss: "video",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:cloud-arrow-down",
        icon: IconData::FONT_AWESOME_SOLID_CLOUD_ARROW_DOWN,
        words: &[MappedWord {
            hanzi: "下载",
            pinyin: "xià zǎi",
            gloss: "download",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:cloud-arrow-up",
        icon: IconData::FONT_AWESOME_SOLID_CLOUD_ARROW_UP,
        words: &[MappedWord {
            hanzi: "上传",
            pinyin: "shàng chuán",
            gloss: "upload",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:printer",
        icon: IconData::HEROICONS_OUTLINE_PRINTER,
        words: &[MappedWord {
            hanzi: "打印机",
            pinyin: "dǎ yìn jī",
            gloss: "printer",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-solid:radio",
        icon: IconData::HEROICONS_SOLID_RADIO,
        words: &[MappedWord {
            hanzi: "收音机",
            pinyin: "shōu yīn jī",
            gloss: "radio receiver",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-solid:rocket-launch",
        icon: IconData::HEROICONS_SOLID_ROCKET_LAUNCH,
        words: &[MappedWord {
            hanzi: "发射",
            pinyin: "fā shè",
            gloss: "launch",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:plug-24",
        icon: IconData::OCTICONS_PLUG_24,
        words: &[MappedWord {
            hanzi: "插头",
            pinyin: "chā tóu",
            gloss: "plug",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "feather:aperture",
        icon: IconData::FEATHER_APERTURE,
        words: &[MappedWord {
            hanzi: "光圈",
            pinyin: "guāng quān",
            gloss: "aperture",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:archive-box-arrow-down",
        icon: IconData::HEROICONS_OUTLINE_ARCHIVE_BOX_ARROW_DOWN,
        words: &[MappedWord {
            hanzi: "归档",
            pinyin: "guī dàng",
            gloss: "archive",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:cloud-arrow-down",
        icon: IconData::HEROICONS_OUTLINE_CLOUD_ARROW_DOWN,
        words: &[MappedWord {
            hanzi: "下载",
            pinyin: "xià zǎi",
            gloss: "download",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:cloud-arrow-up",
        icon: IconData::HEROICONS_OUTLINE_CLOUD_ARROW_UP,
        words: &[MappedWord {
            hanzi: "上传",
            pinyin: "shàng chuán",
            gloss: "upload",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:eye-slash",
        icon: IconData::HEROICONS_OUTLINE_EYE_SLASH,
        words: &[MappedWord {
            hanzi: "隐藏",
            pinyin: "yǐn cáng",
            gloss: "hide",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:photo",
        icon: IconData::HEROICONS_OUTLINE_PHOTO,
        words: &[MappedWord {
            hanzi: "照片",
            pinyin: "zhào piàn",
            gloss: "photograph",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:server-stack",
        icon: IconData::HEROICONS_OUTLINE_SERVER_STACK,
        words: &[MappedWord {
            hanzi: "服务器",
            pinyin: "fú wù qì",
            gloss: "server",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:speaker-wave",
        icon: IconData::HEROICONS_OUTLINE_SPEAKER_WAVE,
        words: &[MappedWord {
            hanzi: "扬声器",
            pinyin: "yáng shēng qì",
            gloss: "speaker",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:backward",
        icon: IconData::HEROICONS_OUTLINE_BACKWARD,
        words: &[MappedWord {
            hanzi: "快退",
            pinyin: "kuài tuì",
            gloss: "rewind",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:forward",
        icon: IconData::HEROICONS_OUTLINE_FORWARD,
        words: &[MappedWord {
            hanzi: "快进",
            pinyin: "kuài jìn",
            gloss: "fast forward",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:document-text",
        icon: IconData::HEROICONS_OUTLINE_DOCUMENT_TEXT,
        words: &[MappedWord {
            hanzi: "文档",
            pinyin: "wén dàng",
            gloss: "document",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:magnifying-glass-minus",
        icon: IconData::HEROICONS_OUTLINE_MAGNIFYING_GLASS_MINUS,
        words: &[MappedWord {
            hanzi: "缩小",
            pinyin: "suō xiǎo",
            gloss: "zoom out",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:magnifying-glass-plus",
        icon: IconData::HEROICONS_OUTLINE_MAGNIFYING_GLASS_PLUS,
        words: &[MappedWord {
            hanzi: "放大",
            pinyin: "fàng dà",
            gloss: "magnify",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:pencil-square",
        icon: IconData::HEROICONS_OUTLINE_PENCIL_SQUARE,
        words: &[MappedWord {
            hanzi: "编辑",
            pinyin: "biān jí",
            gloss: "edit",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:square-3-stack-3-d",
        icon: IconData::HEROICONS_OUTLINE_SQUARE_3_STACK_3_D,
        words: &[MappedWord {
            hanzi: "图层",
            pinyin: "tú céng",
            gloss: "layers",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:user-gear",
        icon: IconData::FONT_AWESOME_SOLID_USER_GEAR,
        words: &[MappedWord {
            hanzi: "管理员",
            pinyin: "guǎn lǐ yuán",
            gloss: "administrator",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:arrow-down-a-z",
        icon: IconData::FONT_AWESOME_SOLID_ARROW_DOWN_A_Z,
        words: &[MappedWord {
            hanzi: "排序",
            pinyin: "pái xù",
            gloss: "sort",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:arrow-down-z-a",
        icon: IconData::FONT_AWESOME_SOLID_ARROW_DOWN_Z_A,
        words: &[MappedWord {
            hanzi: "降序",
            pinyin: "jiàng xù",
            gloss: "descending order",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-json",
        icon: IconData::LUCIDE_FILE_JSON,
        words: &[MappedWord {
            hanzi: "代码",
            pinyin: "dài mǎ",
            gloss: "code file",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:mouse-pointer-click",
        icon: IconData::LUCIDE_MOUSE_POINTER_CLICK,
        words: &[MappedWord {
            hanzi: "点击",
            pinyin: "diǎn jī",
            gloss: "click",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:text-cursor-input",
        icon: IconData::LUCIDE_TEXT_CURSOR_INPUT,
        words: &[MappedWord {
            hanzi: "输入",
            pinyin: "shū rù",
            gloss: "text input",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:file-csv",
        icon: IconData::FONT_AWESOME_SOLID_FILE_CSV,
        words: &[MappedWord {
            hanzi: "表格",
            pinyin: "biǎo gé",
            gloss: "tabular data",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:file-pdf",
        icon: IconData::FONT_AWESOME_SOLID_FILE_PDF,
        words: &[MappedWord {
            hanzi: "文档",
            pinyin: "wén dàng",
            gloss: "document",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:folder-tree",
        icon: IconData::FONT_AWESOME_SOLID_FOLDER_TREE,
        words: &[MappedWord {
            hanzi: "目录",
            pinyin: "mù lù",
            gloss: "directory tree",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:mobile-button",
        icon: IconData::FONT_AWESOME_SOLID_MOBILE_BUTTON,
        words: &[MappedWord {
            hanzi: "手机",
            pinyin: "shǒu jī",
            gloss: "mobile phone",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:device-camera-16",
        icon: IconData::OCTICONS_DEVICE_CAMERA_16,
        words: &[MappedWord {
            hanzi: "照相机",
            pinyin: "zhào xiàng jī",
            gloss: "camera",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:code-review-24",
        icon: IconData::OCTICONS_CODE_REVIEW_24,
        words: &[MappedWord {
            hanzi: "审查",
            pinyin: "shěn chá",
            gloss: "review code",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:device-desktop-24",
        icon: IconData::OCTICONS_DEVICE_DESKTOP_24,
        words: &[MappedWord {
            hanzi: "显示器",
            pinyin: "xiǎn shì qì",
            gloss: "monitor",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:list-video",
        icon: IconData::LUCIDE_LIST_VIDEO,
        words: &[MappedWord {
            hanzi: "播放列表",
            pinyin: "bō fàng liè biǎo",
            gloss: "playlist",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:plug-zap",
        icon: IconData::LUCIDE_PLUG_ZAP,
        words: &[MappedWord {
            hanzi: "电源",
            pinyin: "diàn yuán",
            gloss: "power supply",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:cloud-offline-24",
        icon: IconData::OCTICONS_CLOUD_OFFLINE_24,
        words: &[MappedWord {
            hanzi: "离线",
            pinyin: "lí xiàn",
            gloss: "offline",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:device-camera-video-24",
        icon: IconData::OCTICONS_DEVICE_CAMERA_VIDEO_24,
        words: &[MappedWord {
            hanzi: "摄像机",
            pinyin: "shè xiàng jī",
            gloss: "video camera",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:file-binary-16",
        icon: IconData::OCTICONS_FILE_BINARY_16,
        words: &[MappedWord {
            hanzi: "二进制",
            pinyin: "èr jìn zhì",
            gloss: "binary",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:repeat-1",
        icon: IconData::LUCIDE_REPEAT_1,
        words: &[MappedWord {
            hanzi: "循环",
            pinyin: "xún huán",
            gloss: "loop; repeat",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:text-cursor",
        icon: IconData::LUCIDE_TEXT_CURSOR,
        words: &[MappedWord {
            hanzi: "光标",
            pinyin: "guāng biāo",
            gloss: "cursor",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:user-plus",
        icon: IconData::LUCIDE_USER_PLUS,
        words: &[MappedWord {
            hanzi: "添加",
            pinyin: "tiān jiā",
            gloss: "add",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:usb-micro",
        icon: IconData::BOOTSTRAP_USB_MICRO,
        words: &[MappedWord {
            hanzi: "接口",
            pinyin: "jiē kǒu",
            gloss: "connector",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:archive-24",
        icon: IconData::OCTICONS_ARCHIVE_24,
        words: &[MappedWord {
            hanzi: "归档",
            pinyin: "guī dàng",
            gloss: "archive",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:key-asterisk-16",
        icon: IconData::OCTICONS_KEY_ASTERISK_16,
        words: &[MappedWord {
            hanzi: "密码",
            pinyin: "mì mǎ",
            gloss: "password",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:folder-symlink",
        icon: IconData::LUCIDE_FOLDER_SYMLINK,
        words: &[MappedWord {
            hanzi: "快捷方式",
            pinyin: "kuài jié fāng shì",
            gloss: "computer shortcut",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:sort-asc",
        icon: IconData::LUCIDE_SORT_ASC,
        words: &[MappedWord {
            hanzi: "升序",
            pinyin: "shēng xù",
            gloss: "ascending order",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:sort-desc",
        icon: IconData::LUCIDE_SORT_DESC,
        words: &[MappedWord {
            hanzi: "降序",
            pinyin: "jiàng xù",
            gloss: "descending order",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:delete-left",
        icon: IconData::FONT_AWESOME_SOLID_DELETE_LEFT,
        words: &[MappedWord {
            hanzi: "退格键",
            pinyin: "tuì gé jiàn",
            gloss: "backspace key",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:badge-vr",
        icon: IconData::BOOTSTRAP_BADGE_VR,
        words: &[MappedWord {
            hanzi: "虚拟现实",
            pinyin: "xū nǐ xiàn shí",
            gloss: "virtual reality",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:file-binary",
        icon: IconData::BOOTSTRAP_FILE_BINARY,
        words: &[MappedWord {
            hanzi: "二进制",
            pinyin: "èr jìn zhì",
            gloss: "binary numeral system",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:file-music",
        icon: IconData::BOOTSTRAP_FILE_MUSIC,
        words: &[MappedWord {
            hanzi: "音频文件",
            pinyin: "yīn pín wén jiàn",
            gloss: "audio file",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:file-spreadsheet",
        icon: IconData::BOOTSTRAP_FILE_SPREADSHEET,
        words: &[MappedWord {
            hanzi: "电子表格",
            pinyin: "diàn zǐ biǎo gé",
            gloss: "spreadsheet",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:log-in",
        icon: IconData::LUCIDE_LOG_IN,
        words: &[MappedWord {
            hanzi: "登入",
            pinyin: "dēng rù",
            gloss: "log in",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:flip-vertical",
        icon: IconData::LUCIDE_FLIP_VERTICAL,
        words: &[MappedWord {
            hanzi: "翻转",
            pinyin: "fān zhuǎn",
            gloss: "flip vertically",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:clipboard-type",
        icon: IconData::LUCIDE_CLIPBOARD_TYPE,
        words: &[MappedWord {
            hanzi: "剪贴板",
            pinyin: "jiǎn tiē bǎn",
            gloss: "clipboard (computing)",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:download-cloud",
        icon: IconData::LUCIDE_DOWNLOAD_CLOUD,
        words: &[MappedWord {
            hanzi: "下载",
            pinyin: "xià zǎi",
            gloss: "download",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:upload-cloud",
        icon: IconData::LUCIDE_UPLOAD_CLOUD,
        words: &[MappedWord {
            hanzi: "上传",
            pinyin: "shàng chuán",
            gloss: "upload",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-volume",
        icon: IconData::LUCIDE_FILE_VOLUME,
        words: &[MappedWord {
            hanzi: "音频",
            pinyin: "yīn pín",
            gloss: "audio",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:list-checks",
        icon: IconData::LUCIDE_LIST_CHECKS,
        words: &[MappedWord {
            hanzi: "清单",
            pinyin: "qīng dān",
            gloss: "checklist",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:file-down",
        icon: IconData::LUCIDE_FILE_DOWN,
        words: &[MappedWord {
            hanzi: "下载",
            pinyin: "xià zǎi",
            gloss: "download",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-up",
        icon: IconData::LUCIDE_FILE_UP,
        words: &[MappedWord {
            hanzi: "上传",
            pinyin: "shàng chuán",
            gloss: "upload",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:database-lock",
        icon: IconData::BOOTSTRAP_DATABASE_LOCK,
        words: &[MappedWord {
            hanzi: "锁定",
            pinyin: "suǒ dìng",
            gloss: "lock a database",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:plugin",
        icon: IconData::BOOTSTRAP_PLUGIN,
        words: &[MappedWord {
            hanzi: "插件",
            pinyin: "chā jiàn",
            gloss: "plug-in",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:fullscreen",
        icon: IconData::BOOTSTRAP_FULLSCREEN,
        words: &[MappedWord {
            hanzi: "全屏",
            pinyin: "quán píng",
            gloss: "full screen",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:eject",
        icon: IconData::BOOTSTRAP_EJECT,
        words: &[MappedWord {
            hanzi: "弹出",
            pinyin: "tán chū",
            gloss: "eject",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:rewind",
        icon: IconData::BOOTSTRAP_REWIND,
        words: &[MappedWord {
            hanzi: "倒带",
            pinyin: "dào dài",
            gloss: "rewind",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:fast-forward",
        icon: IconData::BOOTSTRAP_FAST_FORWARD,
        words: &[MappedWord {
            hanzi: "快进",
            pinyin: "kuài jìn",
            gloss: "fast forward",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:regex",
        icon: IconData::BOOTSTRAP_REGEX,
        words: &[MappedWord {
            hanzi: "正则表达式",
            pinyin: "zhèng zé biǎo dá shì",
            gloss: "regular expression",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:lock-open",
        icon: IconData::FONT_AWESOME_SOLID_LOCK_OPEN,
        words: &[MappedWord {
            hanzi: "解锁",
            pinyin: "jiě suǒ",
            gloss: "unlock",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:trash-arrow-up",
        icon: IconData::FONT_AWESOME_SOLID_TRASH_ARROW_UP,
        words: &[MappedWord {
            hanzi: "恢复",
            pinyin: "huī fù",
            gloss: "restore",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:indent",
        icon: IconData::LUCIDE_INDENT,
        words: &[MappedWord {
            hanzi: "缩进",
            pinyin: "suō jìn",
            gloss: "indent text",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-diff",
        icon: IconData::LUCIDE_FILE_DIFF,
        words: &[MappedWord {
            hanzi: "差异",
            pinyin: "chā yì",
            gloss: "file differences",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-json-2",
        icon: IconData::LUCIDE_FILE_JSON_2,
        words: &[MappedWord {
            hanzi: "代码",
            pinyin: "dài mǎ",
            gloss: "code (JSON file)",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:folder-heart",
        icon: IconData::LUCIDE_FOLDER_HEART,
        words: &[MappedWord {
            hanzi: "收藏夹",
            pinyin: "shōu cáng jiā",
            gloss: "favorites folder",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:volume",
        icon: IconData::LUCIDE_VOLUME,
        words: &[MappedWord {
            hanzi: "扬声器",
            pinyin: "yáng shēng qì",
            gloss: "loudspeaker",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:cursor-text",
        icon: IconData::BOOTSTRAP_CURSOR_TEXT,
        words: &[MappedWord {
            hanzi: "光标",
            pinyin: "guāng biāo",
            gloss: "text cursor",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:text-center",
        icon: IconData::BOOTSTRAP_TEXT_CENTER,
        words: &[MappedWord {
            hanzi: "居中",
            pinyin: "jū zhōng",
            gloss: "center alignment",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:bluetooth-connected",
        icon: IconData::LUCIDE_BLUETOOTH_CONNECTED,
        words: &[MappedWord {
            hanzi: "连接",
            pinyin: "lián jiē",
            gloss: "connect via Bluetooth",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-output",
        icon: IconData::LUCIDE_FILE_OUTPUT,
        words: &[MappedWord {
            hanzi: "导出",
            pinyin: "dǎo chū",
            gloss: "export data",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:folder-input",
        icon: IconData::LUCIDE_FOLDER_INPUT,
        words: &[MappedWord {
            hanzi: "导入",
            pinyin: "dǎo rù",
            gloss: "import data",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:align-center-horizontal",
        icon: IconData::LUCIDE_ALIGN_CENTER_HORIZONTAL,
        words: &[MappedWord {
            hanzi: "居中",
            pinyin: "jū zhōng",
            gloss: "centre alignment",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:align-horizontal-space-between",
        icon: IconData::LUCIDE_ALIGN_HORIZONTAL_SPACE_BETWEEN,
        words: &[MappedWord {
            hanzi: "间隔",
            pinyin: "jiàn gé",
            gloss: "spacing between elements",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:align-vertical-distribute-center",
        icon: IconData::LUCIDE_ALIGN_VERTICAL_DISTRIBUTE_CENTER,
        words: &[MappedWord {
            hanzi: "分布",
            pinyin: "fēn bù",
            gloss: "distribute vertically",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:bookmark-plus",
        icon: IconData::LUCIDE_BOOKMARK_PLUS,
        words: &[MappedWord {
            hanzi: "收藏",
            pinyin: "shōu cáng",
            gloss: "bookmark or save",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:clipboard-x",
        icon: IconData::LUCIDE_CLIPBOARD_X,
        words: &[MappedWord {
            hanzi: "作废",
            pinyin: "zuò fèi",
            gloss: "invalidate a record",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-input",
        icon: IconData::LUCIDE_FILE_INPUT,
        words: &[MappedWord {
            hanzi: "输入",
            pinyin: "shū rù",
            gloss: "input into a file",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-type",
        icon: IconData::LUCIDE_FILE_TYPE,
        words: &[MappedWord {
            hanzi: "字体",
            pinyin: "zì tǐ",
            gloss: "typeface",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:folder-closed",
        icon: IconData::LUCIDE_FOLDER_CLOSED,
        words: &[MappedWord {
            hanzi: "文件夹",
            pinyin: "wén jiàn jiā",
            gloss: "closed folder",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:git-branch-plus",
        icon: IconData::LUCIDE_GIT_BRANCH_PLUS,
        words: &[MappedWord {
            hanzi: "分支",
            pinyin: "fēn zhī",
            gloss: "branch",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:list-plus",
        icon: IconData::LUCIDE_LIST_PLUS,
        words: &[MappedWord {
            hanzi: "添加",
            pinyin: "tiān jiā",
            gloss: "add an item",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:locate",
        icon: IconData::LUCIDE_LOCATE,
        words: &[MappedWord {
            hanzi: "定位",
            pinyin: "dìng wèi",
            gloss: "locate",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:move-3-d",
        icon: IconData::LUCIDE_MOVE_3_D,
        words: &[MappedWord {
            hanzi: "三维",
            pinyin: "sān wéi",
            gloss: "three dimensions",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:package-check",
        icon: IconData::LUCIDE_PACKAGE_CHECK,
        words: &[MappedWord {
            hanzi: "验收",
            pinyin: "yàn shōu",
            gloss: "accept inspected goods",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:scaling",
        icon: IconData::LUCIDE_SCALING,
        words: &[MappedWord {
            hanzi: "缩放",
            pinyin: "suō fàng",
            gloss: "scale an object",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:separator-horizontal",
        icon: IconData::LUCIDE_SEPARATOR_HORIZONTAL,
        words: &[MappedWord {
            hanzi: "分隔",
            pinyin: "fēn gé",
            gloss: "separate",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:user-check",
        icon: IconData::LUCIDE_USER_CHECK,
        words: &[MappedWord {
            hanzi: "核实",
            pinyin: "hé shí",
            gloss: "verify a user",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:trash-can-arrow-up",
        icon: IconData::FONT_AWESOME_SOLID_TRASH_CAN_ARROW_UP,
        words: &[MappedWord {
            hanzi: "回收",
            pinyin: "huí shōu",
            gloss: "retrieve discarded item",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:window-maximize",
        icon: IconData::FONT_AWESOME_SOLID_WINDOW_MAXIMIZE,
        words: &[MappedWord {
            hanzi: "最大化",
            pinyin: "zuì dà huà",
            gloss: "maximize window",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:badge-hd",
        icon: IconData::BOOTSTRAP_BADGE_HD,
        words: &[MappedWord {
            hanzi: "高清",
            pinyin: "gāo qīng",
            gloss: "high definition",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:badge-3-d",
        icon: IconData::BOOTSTRAP_BADGE_3_D,
        words: &[MappedWord {
            hanzi: "立体",
            pinyin: "lì tǐ",
            gloss: "three-dimensional",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:displayport",
        icon: IconData::BOOTSTRAP_DISPLAYPORT,
        words: &[MappedWord {
            hanzi: "接口",
            pinyin: "jiē kǒu",
            gloss: "display connector",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:file-earmark-binary",
        icon: IconData::BOOTSTRAP_FILE_EARMARK_BINARY,
        words: &[MappedWord {
            hanzi: "二进制",
            pinyin: "èr jìn zhì",
            gloss: "binary notation",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:file-earmark-lock",
        icon: IconData::BOOTSTRAP_FILE_EARMARK_LOCK,
        words: &[MappedWord {
            hanzi: "加密",
            pinyin: "jiā mì",
            gloss: "encrypt a file",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:file-earmark-zip",
        icon: IconData::BOOTSTRAP_FILE_EARMARK_ZIP,
        words: &[MappedWord {
            hanzi: "压缩",
            pinyin: "yā suō",
            gloss: "compress a file",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:folder-symlink",
        icon: IconData::BOOTSTRAP_FOLDER_SYMLINK,
        words: &[MappedWord {
            hanzi: "链接",
            pinyin: "liàn jiē",
            gloss: "link to folder",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:shield-lock",
        icon: IconData::BOOTSTRAP_SHIELD_LOCK,
        words: &[MappedWord {
            hanzi: "防护",
            pinyin: "fáng hù",
            gloss: "protect",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:chevrons-left-right",
        icon: IconData::LUCIDE_CHEVRONS_LEFT_RIGHT,
        words: &[MappedWord {
            hanzi: "展开",
            pinyin: "zhǎn kāi",
            gloss: "expand sideways",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:chevrons-right-left",
        icon: IconData::LUCIDE_CHEVRONS_RIGHT_LEFT,
        words: &[MappedWord {
            hanzi: "收拢",
            pinyin: "shōu lǒng",
            gloss: "draw together",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:code-2",
        icon: IconData::LUCIDE_CODE_2,
        words: &[MappedWord {
            hanzi: "源代码",
            pinyin: "yuán dài mǎ",
            gloss: "source code",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-bar-chart",
        icon: IconData::LUCIDE_FILE_BAR_CHART,
        words: &[MappedWord {
            hanzi: "报表",
            pinyin: "bào biǎo",
            gloss: "report with charts",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-check",
        icon: IconData::LUCIDE_FILE_CHECK,
        words: &[MappedWord {
            hanzi: "审核",
            pinyin: "shěn hé",
            gloss: "review a document",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-edit",
        icon: IconData::LUCIDE_FILE_EDIT,
        words: &[MappedWord {
            hanzi: "修订",
            pinyin: "xiū dìng",
            gloss: "revise a document",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-key-2",
        icon: IconData::LUCIDE_FILE_KEY_2,
        words: &[MappedWord {
            hanzi: "密钥",
            pinyin: "mì yào",
            gloss: "cryptographic key",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-volume-2",
        icon: IconData::LUCIDE_FILE_VOLUME_2,
        words: &[MappedWord {
            hanzi: "音频",
            pinyin: "yīn pín",
            gloss: "audio file",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:folder-down",
        icon: IconData::LUCIDE_FOLDER_DOWN,
        words: &[MappedWord {
            hanzi: "下载",
            pinyin: "xià zǎi",
            gloss: "download",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:folder-up",
        icon: IconData::LUCIDE_FOLDER_UP,
        words: &[MappedWord {
            hanzi: "上传",
            pinyin: "shàng chuán",
            gloss: "upload",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:layout-grid",
        icon: IconData::LUCIDE_LAYOUT_GRID,
        words: &[MappedWord {
            hanzi: "网格",
            pinyin: "wǎng gé",
            gloss: "grid",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:mail-check",
        icon: IconData::LUCIDE_MAIL_CHECK,
        words: &[MappedWord {
            hanzi: "送达",
            pinyin: "sòng dá",
            gloss: "deliver",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:mouse-pointer-2",
        icon: IconData::LUCIDE_MOUSE_POINTER_2,
        words: &[MappedWord {
            hanzi: "光标",
            pinyin: "guāng biāo",
            gloss: "cursor",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:pause-circle",
        icon: IconData::LUCIDE_PAUSE_CIRCLE,
        words: &[MappedWord {
            hanzi: "暂停",
            pinyin: "zàn tíng",
            gloss: "pause",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:rss",
        icon: IconData::LUCIDE_RSS,
        words: &[MappedWord {
            hanzi: "订阅",
            pinyin: "dìng yuè",
            gloss: "subscribe to a feed",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:separator-vertical",
        icon: IconData::LUCIDE_SEPARATOR_VERTICAL,
        words: &[MappedWord {
            hanzi: "分隔",
            pinyin: "fēn gé",
            gloss: "separate vertically",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:signal-high",
        icon: IconData::LUCIDE_SIGNAL_HIGH,
        words: &[MappedWord {
            hanzi: "信号",
            pinyin: "xìn hào",
            gloss: "signal strength",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:terminal-square",
        icon: IconData::LUCIDE_TERMINAL_SQUARE,
        words: &[MappedWord {
            hanzi: "终端",
            pinyin: "zhōng duān",
            gloss: "terminal",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:arrow-up-9-1",
        icon: IconData::FONT_AWESOME_SOLID_ARROW_UP_9_1,
        words: &[MappedWord {
            hanzi: "降序",
            pinyin: "jiàng xù",
            gloss: "descending order",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:arrow-up-a-z",
        icon: IconData::FONT_AWESOME_SOLID_ARROW_UP_A_Z,
        words: &[MappedWord {
            hanzi: "升序",
            pinyin: "shēng xù",
            gloss: "ascending order",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:file-lines",
        icon: IconData::FONT_AWESOME_SOLID_FILE_LINES,
        words: &[MappedWord {
            hanzi: "文档",
            pinyin: "wén dàng",
            gloss: "document",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:images",
        icon: IconData::BOOTSTRAP_IMAGES,
        words: &[MappedWord {
            hanzi: "图片",
            pinyin: "tú piàn",
            gloss: "images",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:inboxes",
        icon: IconData::BOOTSTRAP_INBOXES,
        words: &[MappedWord {
            hanzi: "收件箱",
            pinyin: "shōu jiàn xiāng",
            gloss: "inboxes",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:person-video-2",
        icon: IconData::BOOTSTRAP_PERSON_VIDEO_2,
        words: &[MappedWord {
            hanzi: "视频会议",
            pinyin: "shì pín huì yì",
            gloss: "video conference",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:robot",
        icon: IconData::BOOTSTRAP_ROBOT,
        words: &[MappedWord {
            hanzi: "机器人",
            pinyin: "jī qì rén",
            gloss: "robot",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:cursor-arrow-rays",
        icon: IconData::HEROICONS_OUTLINE_CURSOR_ARROW_RAYS,
        words: &[MappedWord {
            hanzi: "点击",
            pinyin: "diǎn jī",
            gloss: "click",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:megaphone-24",
        icon: IconData::OCTICONS_MEGAPHONE_24,
        words: &[MappedWord {
            hanzi: "扩音器",
            pinyin: "kuò yīn qì",
            gloss: "megaphone",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:workflow-16",
        icon: IconData::OCTICONS_WORKFLOW_16,
        words: &[MappedWord {
            hanzi: "流程",
            pinyin: "liú chéng",
            gloss: "workflow",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:code-review-16",
        icon: IconData::OCTICONS_CODE_REVIEW_16,
        words: &[MappedWord {
            hanzi: "审查",
            pinyin: "shěn chá",
            gloss: "to examine or review",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:desktop-download-24",
        icon: IconData::OCTICONS_DESKTOP_DOWNLOAD_24,
        words: &[MappedWord {
            hanzi: "下载",
            pinyin: "xià zǎi",
            gloss: "download",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:file-symlink-file-24",
        icon: IconData::OCTICONS_FILE_SYMLINK_FILE_24,
        words: &[MappedWord {
            hanzi: "快捷方式",
            pinyin: "kuài jié fāng shì",
            gloss: "shortcut",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:package-dependencies-16",
        icon: IconData::OCTICONS_PACKAGE_DEPENDENCIES_16,
        words: &[MappedWord {
            hanzi: "依赖",
            pinyin: "yī lài",
            gloss: "to depend on",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:cursor-arrow-ripple",
        icon: IconData::HEROICONS_OUTLINE_CURSOR_ARROW_RIPPLE,
        words: &[MappedWord {
            hanzi: "点击",
            pinyin: "diǎn jī",
            gloss: "click",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:queue-list",
        icon: IconData::HEROICONS_OUTLINE_QUEUE_LIST,
        words: &[MappedWord {
            hanzi: "队列",
            pinyin: "duì liè",
            gloss: "queue",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:file-cog",
        icon: IconData::LUCIDE_FILE_COG,
        words: &[MappedWord {
            hanzi: "配置",
            pinyin: "pèi zhì",
            gloss: "configuration",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:cloud-cog",
        icon: IconData::LUCIDE_CLOUD_COG,
        words: &[MappedWord {
            hanzi: "云计算",
            pinyin: "yún jì suàn",
            gloss: "cloud computing",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:folder-output",
        icon: IconData::LUCIDE_FOLDER_OUTPUT,
        words: &[MappedWord {
            hanzi: "导出",
            pinyin: "dǎo chū",
            gloss: "export",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "lucide:signal-medium",
        icon: IconData::LUCIDE_SIGNAL_MEDIUM,
        words: &[MappedWord {
            hanzi: "信号",
            pinyin: "xìn hào",
            gloss: "signal",
            kind: AssociationKind::Conceptual,
        }],
    },
];
