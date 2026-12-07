use super::{AssociationKind, IconAssociation, MappedWord};
use yew_icons::IconData;

pub(super) const ASSOCIATIONS: &[IconAssociation] = &[
    IconAssociation {
        key: "lucide:car",
        icon: IconData::LUCIDE_CAR,
        words: &[
            MappedWord {
                hanzi: "汽车",
                pinyin: "qì chē",
                gloss: "car; automobile",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "开车",
                pinyin: "kāi chē",
                gloss: "drive a car",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "司机",
                pinyin: "sī jī",
                gloss: "driver",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "上车",
                pinyin: "shàng chē",
                gloss: "board a vehicle",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "下车",
                pinyin: "xià chē",
                gloss: "get off a vehicle",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "轿车",
                pinyin: "jiào chē",
                gloss: "passenger sedan",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "驾驶员",
                pinyin: "jià shǐ yuán",
                gloss: "driver",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "驾车",
                pinyin: "jià chē",
                gloss: "drive a car",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "车子",
                pinyin: "chē zi",
                gloss: "car",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "车辆",
                pinyin: "chē liàng",
                gloss: "vehicle",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:train",
        icon: IconData::LUCIDE_TRAIN,
        words: &[
            MappedWord {
                hanzi: "火车",
                pinyin: "huǒ chē",
                gloss: "train",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "车站",
                pinyin: "chē zhàn",
                gloss: "station",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "铁路",
                pinyin: "tiě lù",
                gloss: "railway",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "上车",
                pinyin: "shàng chē",
                gloss: "board a vehicle",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "下车",
                pinyin: "xià chē",
                gloss: "get off a vehicle",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "列车",
                pinyin: "liè chē",
                gloss: "train",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "铁轨",
                pinyin: "tiě guǐ",
                gloss: "railway tracks",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "铁道",
                pinyin: "tiě dào",
                gloss: "railway",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "火车票",
                pinyin: "huǒ chē piào",
                gloss: "train ticket",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "铁路线",
                pinyin: "tiě lù xiàn",
                gloss: "railway line",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:plane",
        icon: IconData::LUCIDE_PLANE,
        words: &[
            MappedWord {
                hanzi: "飞机",
                pinyin: "fēi jī",
                gloss: "airplane",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "航空",
                pinyin: "háng kōng",
                gloss: "aviation",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "航班",
                pinyin: "háng bān",
                gloss: "flight",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "飞行",
                pinyin: "fēi xíng",
                gloss: "fly; flight",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "起飞",
                pinyin: "qǐ fēi",
                gloss: "take off",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "机票",
                pinyin: "jī piào",
                gloss: "air ticket",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "航空公司",
                pinyin: "háng kōng gōng sī",
                gloss: "airline",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "登机",
                pinyin: "dēng jī",
                gloss: "board an aircraft",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "降落",
                pinyin: "jiàng luò",
                gloss: "land (aircraft)",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "机场",
                pinyin: "jī chǎng",
                gloss: "airport",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "飞行员",
                pinyin: "fēi xíng yuán",
                gloss: "pilot",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "客机",
                pinyin: "kè jī",
                gloss: "passenger aircraft",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:bike",
        icon: IconData::LUCIDE_BIKE,
        words: &[
            MappedWord {
                hanzi: "自行车",
                pinyin: "zì xíng chē",
                gloss: "bicycle",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "单车",
                pinyin: "dān chē",
                gloss: "bicycle",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "骑车",
                pinyin: "qí chē",
                gloss: "ride a bicycle",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "骑行",
                pinyin: "qí xíng",
                gloss: "cycling",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "自行车道",
                pinyin: "zì xíng chē dào",
                gloss: "cycle lane",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "脚踏车",
                pinyin: "jiǎo tà chē",
                gloss: "bicycle",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:bus",
        icon: IconData::LUCIDE_BUS,
        words: &[
            MappedWord {
                hanzi: "公共汽车",
                pinyin: "gōng gòng qì chē",
                gloss: "bus",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "公交车",
                pinyin: "gōng jiāo chē",
                gloss: "bus",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "巴士",
                pinyin: "bā shì",
                gloss: "bus",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "公交",
                pinyin: "gōng jiāo",
                gloss: "public transport",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "公交站",
                pinyin: "gōng jiāo zhàn",
                gloss: "bus stop",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "客车",
                pinyin: "kè chē",
                gloss: "passenger bus",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "公车",
                pinyin: "gōng chē",
                gloss: "public bus",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:truck",
        icon: IconData::LUCIDE_TRUCK,
        words: &[
            MappedWord {
                hanzi: "卡车",
                pinyin: "kǎ chē",
                gloss: "truck",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "货车",
                pinyin: "huò chē",
                gloss: "goods vehicle",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "货运",
                pinyin: "huò yùn",
                gloss: "freight transport",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "运输",
                pinyin: "yùn shū",
                gloss: "transport goods",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "载货",
                pinyin: "zài huò",
                gloss: "freight; load",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:ship",
        icon: IconData::FONT_AWESOME_SOLID_SHIP,
        words: &[
            MappedWord {
                hanzi: "船",
                pinyin: "chuán",
                gloss: "ship; boat",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "轮船",
                pinyin: "lún chuán",
                gloss: "steamship; ship",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "航海",
                pinyin: "háng hǎi",
                gloss: "sail the seas",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "海运",
                pinyin: "hǎi yùn",
                gloss: "sea transport",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "客轮",
                pinyin: "kè lún",
                gloss: "passenger ship",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "船只",
                pinyin: "chuán zhī",
                gloss: "vessel",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "船舶",
                pinyin: "chuán bó",
                gloss: "vessel",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "lucide:sailboat",
        icon: IconData::LUCIDE_SAILBOAT,
        words: &[
            MappedWord {
                hanzi: "帆船",
                pinyin: "fān chuán",
                gloss: "sailboat",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "船帆",
                pinyin: "chuán fān",
                gloss: "sail",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "扬帆",
                pinyin: "yáng fān",
                gloss: "hoist the sails",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:anchor",
        icon: IconData::LUCIDE_ANCHOR,
        words: &[
            MappedWord {
                hanzi: "锚",
                pinyin: "máo",
                gloss: "anchor",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "船锚",
                pinyin: "chuán máo",
                gloss: "ship anchor",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "抛锚",
                pinyin: "pāo máo",
                gloss: "drop anchor; break down",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "下锚",
                pinyin: "xià máo",
                gloss: "drop anchor",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "lucide:baggage-claim",
        icon: IconData::LUCIDE_BAGGAGE_CLAIM,
        words: &[
            MappedWord {
                hanzi: "行李",
                pinyin: "xíng li",
                gloss: "luggage",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "托运",
                pinyin: "tuō yùn",
                gloss: "check in baggage; consign for transport",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "行李箱",
                pinyin: "xíng li xiāng",
                gloss: "suitcase",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "行囊",
                pinyin: "xíng náng",
                gloss: "travel baggage",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:gas-pump",
        icon: IconData::FONT_AWESOME_SOLID_GAS_PUMP,
        words: &[
            MappedWord {
                hanzi: "加油站",
                pinyin: "jiā yóu zhàn",
                gloss: "filling station",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "加油",
                pinyin: "jiā yóu",
                gloss: "refuel; cheer on",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "汽油",
                pinyin: "qì yóu",
                gloss: "petrol; gasoline",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:caravan",
        icon: IconData::FONT_AWESOME_SOLID_CARAVAN,
        words: &[
            MappedWord {
                hanzi: "房车",
                pinyin: "fáng chē",
                gloss: "caravan; recreational vehicle",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "露营车",
                pinyin: "lù yíng chē",
                gloss: "camper van",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:square-parking",
        icon: IconData::FONT_AWESOME_SOLID_SQUARE_PARKING,
        words: &[
            MappedWord {
                hanzi: "停车",
                pinyin: "tíng chē",
                gloss: "park a vehicle",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "停车场",
                pinyin: "tíng chē chǎng",
                gloss: "car park",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:person-walking-luggage",
        icon: IconData::FONT_AWESOME_SOLID_PERSON_WALKING_LUGGAGE,
        words: &[
            MappedWord {
                hanzi: "旅客",
                pinyin: "lǚ kè",
                gloss: "traveller; passenger",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "游客",
                pinyin: "yóu kè",
                gloss: "tourist",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "出行",
                pinyin: "chū xíng",
                gloss: "travel; go out",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "旅行者",
                pinyin: "lǚ xíng zhě",
                gloss: "traveller",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:tractor",
        icon: IconData::FONT_AWESOME_SOLID_TRACTOR,
        words: &[MappedWord {
            hanzi: "拖拉机",
            pinyin: "tuō lā jī",
            gloss: "tractor",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:motorcycle",
        icon: IconData::FONT_AWESOME_SOLID_MOTORCYCLE,
        words: &[MappedWord {
            hanzi: "摩托车",
            pinyin: "mó tuō chē",
            gloss: "motorcycle",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:helicopter",
        icon: IconData::FONT_AWESOME_SOLID_HELICOPTER,
        words: &[
            MappedWord {
                hanzi: "直升机",
                pinyin: "zhí shēng jī",
                gloss: "helicopter",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "直升飞机",
                pinyin: "zhí shēng fēi jī",
                gloss: "helicopter",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:taxi",
        icon: IconData::FONT_AWESOME_SOLID_TAXI,
        words: &[
            MappedWord {
                hanzi: "出租车",
                pinyin: "chū zū chē",
                gloss: "taxi",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "计程车",
                pinyin: "jì chéng chē",
                gloss: "taxi",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "的士",
                pinyin: "dī shì",
                gloss: "taxi",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:trailer",
        icon: IconData::FONT_AWESOME_SOLID_TRAILER,
        words: &[MappedWord {
            hanzi: "拖车",
            pinyin: "tuō chē",
            gloss: "trailer",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:traffic-light",
        icon: IconData::FONT_AWESOME_SOLID_TRAFFIC_LIGHT,
        words: &[
            MappedWord {
                hanzi: "红绿灯",
                pinyin: "hóng lǜ dēng",
                gloss: "traffic lights",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "交通灯",
                pinyin: "jiāo tōng dēng",
                gloss: "traffic signal",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "信号灯",
                pinyin: "xìn hào dēng",
                gloss: "signal light",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:road",
        icon: IconData::FONT_AWESOME_SOLID_ROAD,
        words: &[
            MappedWord {
                hanzi: "公路",
                pinyin: "gōng lù",
                gloss: "road",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "道路",
                pinyin: "dào lù",
                gloss: "road",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "马路",
                pinyin: "mǎ lù",
                gloss: "road",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:bridge",
        icon: IconData::FONT_AWESOME_SOLID_BRIDGE,
        words: &[MappedWord {
            hanzi: "桥梁",
            pinyin: "qiáo liáng",
            gloss: "bridge",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:suitcase-rolling",
        icon: IconData::FONT_AWESOME_SOLID_SUITCASE_ROLLING,
        words: &[MappedWord {
            hanzi: "拉杆箱",
            pinyin: "lā gǎn xiāng",
            gloss: "rolling suitcase",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:train-tram",
        icon: IconData::FONT_AWESOME_SOLID_TRAIN_TRAM,
        words: &[
            MappedWord {
                hanzi: "有轨电车",
                pinyin: "yǒu guǐ diàn chē",
                gloss: "tram",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "轻轨",
                pinyin: "qīng guǐ",
                gloss: "light rail transit",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:ferry",
        icon: IconData::FONT_AWESOME_SOLID_FERRY,
        words: &[
            MappedWord {
                hanzi: "渡船",
                pinyin: "dù chuán",
                gloss: "ferry",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "轮渡",
                pinyin: "lún dù",
                gloss: "ferry",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "渡轮",
                pinyin: "dù lún",
                gloss: "ferry boat",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:truck-pickup",
        icon: IconData::FONT_AWESOME_SOLID_TRUCK_PICKUP,
        words: &[MappedWord {
            hanzi: "皮卡",
            pinyin: "pí kǎ",
            gloss: "pickup truck",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:road-barrier",
        icon: IconData::FONT_AWESOME_SOLID_ROAD_BARRIER,
        words: &[MappedWord {
            hanzi: "路障",
            pinyin: "lù zhàng",
            gloss: "road barrier",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:car-burst",
        icon: IconData::FONT_AWESOME_SOLID_CAR_BURST,
        words: &[
            MappedWord {
                hanzi: "车祸",
                pinyin: "chē huò",
                gloss: "car crash",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "撞车",
                pinyin: "zhuàng chē",
                gloss: "car collision",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:train-subway",
        icon: IconData::FONT_AWESOME_SOLID_TRAIN_SUBWAY,
        words: &[
            MappedWord {
                hanzi: "地下铁",
                pinyin: "dì xià tiě",
                gloss: "underground railway",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "地铁",
                pinyin: "dì tiě",
                gloss: "subway",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:charging-station",
        icon: IconData::FONT_AWESOME_SOLID_CHARGING_STATION,
        words: &[MappedWord {
            hanzi: "充电站",
            pinyin: "chōng diàn zhàn",
            gloss: "charging station",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:snowplow",
        icon: IconData::FONT_AWESOME_SOLID_SNOWPLOW,
        words: &[MappedWord {
            hanzi: "扫雪车",
            pinyin: "sǎo xuě chē",
            gloss: "snowplow",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:truck-monster",
        icon: IconData::FONT_AWESOME_SOLID_TRUCK_MONSTER,
        words: &[MappedWord {
            hanzi: "越野车",
            pinyin: "yuè yě chē",
            gloss: "monster truck",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:truck-moving",
        icon: IconData::FONT_AWESOME_SOLID_TRUCK_MOVING,
        words: &[MappedWord {
            hanzi: "搬家",
            pinyin: "bān jiā",
            gloss: "moving house",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:truck-ramp-box",
        icon: IconData::FONT_AWESOME_SOLID_TRUCK_RAMP_BOX,
        words: &[MappedWord {
            hanzi: "装卸",
            pinyin: "zhuāng xiè",
            gloss: "loading and unloading",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:jet-fighter",
        icon: IconData::FONT_AWESOME_SOLID_JET_FIGHTER,
        words: &[
            MappedWord {
                hanzi: "战斗机",
                pinyin: "zhàn dòu jī",
                gloss: "fighter aircraft",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "歼击机",
                pinyin: "jiān jī jī",
                gloss: "fighter aircraft",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:shuttle-space",
        icon: IconData::FONT_AWESOME_SOLID_SHUTTLE_SPACE,
        words: &[MappedWord {
            hanzi: "航天飞机",
            pinyin: "háng tiān fēi jī",
            gloss: "space shuttle",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:parachute-box",
        icon: IconData::FONT_AWESOME_SOLID_PARACHUTE_BOX,
        words: &[MappedWord {
            hanzi: "空投",
            pinyin: "kōng tóu",
            gloss: "airdrop",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:signpost-split",
        icon: IconData::BOOTSTRAP_SIGNPOST_SPLIT,
        words: &[MappedWord {
            hanzi: "路标",
            pinyin: "lù biāo",
            gloss: "signpost",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:fuel",
        icon: IconData::LUCIDE_FUEL,
        words: &[MappedWord {
            hanzi: "燃料",
            pinyin: "rán liào",
            gloss: "fuel",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:road-bridge",
        icon: IconData::FONT_AWESOME_SOLID_ROAD_BRIDGE,
        words: &[MappedWord {
            hanzi: "高架桥",
            pinyin: "gāo jià qiáo",
            gloss: "viaduct",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:road-circle-exclamation",
        icon: IconData::FONT_AWESOME_SOLID_ROAD_CIRCLE_EXCLAMATION,
        words: &[MappedWord {
            hanzi: "路况",
            pinyin: "lù kuàng",
            gloss: "road conditions",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:road-lock",
        icon: IconData::FONT_AWESOME_SOLID_ROAD_LOCK,
        words: &[MappedWord {
            hanzi: "封路",
            pinyin: "fēng lù",
            gloss: "road closure",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:car-side",
        icon: IconData::FONT_AWESOME_SOLID_CAR_SIDE,
        words: &[MappedWord {
            hanzi: "小轿车",
            pinyin: "xiǎo jiào chē",
            gloss: "sedan",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:car-tunnel",
        icon: IconData::FONT_AWESOME_SOLID_CAR_TUNNEL,
        words: &[MappedWord {
            hanzi: "隧道",
            pinyin: "suì dào",
            gloss: "tunnel",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:truck-droplet",
        icon: IconData::FONT_AWESOME_SOLID_TRUCK_DROPLET,
        words: &[MappedWord {
            hanzi: "油罐车",
            pinyin: "yóu guàn chē",
            gloss: "tanker truck",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:truck-plane",
        icon: IconData::FONT_AWESOME_SOLID_TRUCK_PLANE,
        words: &[MappedWord {
            hanzi: "空运",
            pinyin: "kōng yùn",
            gloss: "air freight",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:truck-front",
        icon: IconData::FONT_AWESOME_SOLID_TRUCK_FRONT,
        words: &[MappedWord {
            hanzi: "驾驶室",
            pinyin: "jià shǐ shì",
            gloss: "vehicle cab",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:road-circle-check",
        icon: IconData::FONT_AWESOME_SOLID_ROAD_CIRCLE_CHECK,
        words: &[MappedWord {
            hanzi: "通车",
            pinyin: "tōng chē",
            gloss: "open to traffic",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:sign-turn-right",
        icon: IconData::BOOTSTRAP_SIGN_TURN_RIGHT,
        words: &[MappedWord {
            hanzi: "右转",
            pinyin: "yòu zhuǎn",
            gloss: "turn right",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:sign-turn-left",
        icon: IconData::BOOTSTRAP_SIGN_TURN_LEFT,
        words: &[MappedWord {
            hanzi: "左转",
            pinyin: "zuǒ zhuǎn",
            gloss: "turn left",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:sign-dead-end",
        icon: IconData::BOOTSTRAP_SIGN_DEAD_END,
        words: &[MappedWord {
            hanzi: "死胡同",
            pinyin: "sǐ hú tòng",
            gloss: "dead end",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:sign-intersection",
        icon: IconData::BOOTSTRAP_SIGN_INTERSECTION,
        words: &[MappedWord {
            hanzi: "十字路口",
            pinyin: "shí zì lù kǒu",
            gloss: "crossroads",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:sign-intersection-y",
        icon: IconData::BOOTSTRAP_SIGN_INTERSECTION_Y,
        words: &[MappedWord {
            hanzi: "岔路",
            pinyin: "chà lù",
            gloss: "fork in the road",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:scooter",
        icon: IconData::BOOTSTRAP_SCOOTER,
        words: &[MappedWord {
            hanzi: "踏板车",
            pinyin: "tà bǎn chē",
            gloss: "kick scooter",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:speedometer",
        icon: IconData::BOOTSTRAP_SPEEDOMETER,
        words: &[
            MappedWord {
                hanzi: "速度计",
                pinyin: "sù dù jì",
                gloss: "speedometer",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "车速",
                pinyin: "chē sù",
                gloss: "speed of a vehicle",
                kind: AssociationKind::Conceptual,
            },
            MappedWord {
                hanzi: "时速",
                pinyin: "shí sù",
                gloss: "speed measured per hour",
                kind: AssociationKind::Conceptual,
            },
        ],
    },
    IconAssociation {
        key: "font-awesome-solid:car-crash",
        icon: IconData::FONT_AWESOME_SOLID_CAR_CRASH,
        words: &[MappedWord {
            hanzi: "交通意外",
            pinyin: "jiāo tōng yì wài",
            gloss: "traffic accident",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:sleigh",
        icon: IconData::FONT_AWESOME_SOLID_SLEIGH,
        words: &[MappedWord {
            hanzi: "雪橇",
            pinyin: "xuě qiāo",
            gloss: "sleigh",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:plane-slash",
        icon: IconData::FONT_AWESOME_SOLID_PLANE_SLASH,
        words: &[MappedWord {
            hanzi: "停航",
            pinyin: "tíng háng",
            gloss: "suspend flights",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:helicopter-symbol",
        icon: IconData::FONT_AWESOME_SOLID_HELICOPTER_SYMBOL,
        words: &[MappedWord {
            hanzi: "停机坪",
            pinyin: "tíng jī píng",
            gloss: "helipad",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:plane-arrival",
        icon: IconData::FONT_AWESOME_SOLID_PLANE_ARRIVAL,
        words: &[MappedWord {
            hanzi: "着陆",
            pinyin: "zhuó lù",
            gloss: "land",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:train-freight-front",
        icon: IconData::BOOTSTRAP_TRAIN_FREIGHT_FRONT,
        words: &[MappedWord {
            hanzi: "货运列车",
            pinyin: "huò yùn liè chē",
            gloss: "freight train",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:minecart",
        icon: IconData::BOOTSTRAP_MINECART,
        words: &[MappedWord {
            hanzi: "矿车",
            pinyin: "kuàng chē",
            gloss: "mine cart",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:sign-do-not-enter",
        icon: IconData::BOOTSTRAP_SIGN_DO_NOT_ENTER,
        words: &[MappedWord {
            hanzi: "禁止驶入",
            pinyin: "jìn zhǐ shǐ rù",
            gloss: "do not enter",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:tachograph-digital",
        icon: IconData::FONT_AWESOME_SOLID_TACHOGRAPH_DIGITAL,
        words: &[MappedWord {
            hanzi: "行车记录仪",
            pinyin: "xíng chē jì lù yí",
            gloss: "vehicle recorder",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:ev-front",
        icon: IconData::BOOTSTRAP_EV_FRONT,
        words: &[
            MappedWord {
                hanzi: "电动车",
                pinyin: "diàn dòng chē",
                gloss: "electric vehicle",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "电车",
                pinyin: "diàn chē",
                gloss: "electric car",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "bootstrap:cone-striped",
        icon: IconData::BOOTSTRAP_CONE_STRIPED,
        words: &[
            MappedWord {
                hanzi: "路锥",
                pinyin: "lù zhuī",
                gloss: "road cone",
                kind: AssociationKind::Direct,
            },
            MappedWord {
                hanzi: "交通锥",
                pinyin: "jiāo tōng zhuī",
                gloss: "traffic cone",
                kind: AssociationKind::Direct,
            },
        ],
    },
    IconAssociation {
        key: "bootstrap:truck-flatbed",
        icon: IconData::BOOTSTRAP_TRUCK_FLATBED,
        words: &[MappedWord {
            hanzi: "平板车",
            pinyin: "píng bǎn chē",
            gloss: "flatbed truck",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bus",
        icon: IconData::FONT_AWESOME_SOLID_BUS,
        words: &[MappedWord {
            hanzi: "公共汽车",
            pinyin: "gōng gòng qì chē",
            gloss: "bus",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:car",
        icon: IconData::FONT_AWESOME_SOLID_CAR,
        words: &[MappedWord {
            hanzi: "汽车",
            pinyin: "qì chē",
            gloss: "car; automobile",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:plane",
        icon: IconData::FONT_AWESOME_SOLID_PLANE,
        words: &[MappedWord {
            hanzi: "飞机",
            pinyin: "fēi jī",
            gloss: "airplane",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:sailboat",
        icon: IconData::FONT_AWESOME_SOLID_SAILBOAT,
        words: &[MappedWord {
            hanzi: "帆船",
            pinyin: "fān chuán",
            gloss: "sailboat",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:train",
        icon: IconData::FONT_AWESOME_SOLID_TRAIN,
        words: &[MappedWord {
            hanzi: "火车",
            pinyin: "huǒ chē",
            gloss: "train",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:truck",
        icon: IconData::FONT_AWESOME_SOLID_TRUCK,
        words: &[MappedWord {
            hanzi: "卡车",
            pinyin: "kǎ chē",
            gloss: "truck",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:luggage",
        icon: IconData::LUCIDE_LUGGAGE,
        words: &[MappedWord {
            hanzi: "行李箱",
            pinyin: "xíng li xiāng",
            gloss: "suitcase",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "lucide:life-buoy",
        icon: IconData::LUCIDE_LIFE_BUOY,
        words: &[MappedWord {
            hanzi: "救生圈",
            pinyin: "jiù shēng quān",
            gloss: "lifebuoy",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:minecart-loaded",
        icon: IconData::BOOTSTRAP_MINECART_LOADED,
        words: &[MappedWord {
            hanzi: "矿车",
            pinyin: "kuàng chē",
            gloss: "mine cart",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:sign-yield",
        icon: IconData::BOOTSTRAP_SIGN_YIELD,
        words: &[MappedWord {
            hanzi: "让路",
            pinyin: "ràng lù",
            gloss: "give way",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:sign-dead-end-fill",
        icon: IconData::BOOTSTRAP_SIGN_DEAD_END_FILL,
        words: &[MappedWord {
            hanzi: "死胡同",
            pinyin: "sǐ hú tòng",
            gloss: "dead end",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:jet-fighter-up",
        icon: IconData::FONT_AWESOME_SOLID_JET_FIGHTER_UP,
        words: &[MappedWord {
            hanzi: "战斗机",
            pinyin: "zhàn dòu jī",
            gloss: "fighter jet",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:plane-departure",
        icon: IconData::FONT_AWESOME_SOLID_PLANE_DEPARTURE,
        words: &[MappedWord {
            hanzi: "起飞",
            pinyin: "qǐ fēi",
            gloss: "take off",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:truck",
        icon: IconData::BOOTSTRAP_TRUCK,
        words: &[MappedWord {
            hanzi: "卡车",
            pinyin: "kǎ chē",
            gloss: "truck",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:anchor",
        icon: IconData::FONT_AWESOME_SOLID_ANCHOR,
        words: &[MappedWord {
            hanzi: "锚",
            pinyin: "máo",
            gloss: "anchor",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bicycle",
        icon: IconData::FONT_AWESOME_SOLID_BICYCLE,
        words: &[MappedWord {
            hanzi: "自行车",
            pinyin: "zì xíng chē",
            gloss: "bicycle",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:ev-station",
        icon: IconData::BOOTSTRAP_EV_STATION,
        words: &[MappedWord {
            hanzi: "充电站",
            pinyin: "chōng diàn zhàn",
            gloss: "charging station",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:van-shuttle",
        icon: IconData::FONT_AWESOME_SOLID_VAN_SHUTTLE,
        words: &[MappedWord {
            hanzi: "小巴",
            pinyin: "xiǎo bā",
            gloss: "minibus",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:sign-stop-lights",
        icon: IconData::BOOTSTRAP_SIGN_STOP_LIGHTS,
        words: &[MappedWord {
            hanzi: "红绿灯",
            pinyin: "hóng lǜ dēng",
            gloss: "traffic lights",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:sign-intersection-y-fill",
        icon: IconData::BOOTSTRAP_SIGN_INTERSECTION_Y_FILL,
        words: &[MappedWord {
            hanzi: "岔路",
            pinyin: "chà lù",
            gloss: "fork in road",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:road-spikes",
        icon: IconData::FONT_AWESOME_SOLID_ROAD_SPIKES,
        words: &[MappedWord {
            hanzi: "路障",
            pinyin: "lù zhàng",
            gloss: "roadblock",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:taxi-front",
        icon: IconData::BOOTSTRAP_TAXI_FRONT,
        words: &[MappedWord {
            hanzi: "出租车",
            pinyin: "chū zū chē",
            gloss: "taxi",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:road-circle-xmark",
        icon: IconData::FONT_AWESOME_SOLID_ROAD_CIRCLE_XMARK,
        words: &[MappedWord {
            hanzi: "封路",
            pinyin: "fēng lù",
            gloss: "road closure",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:sign-railroad",
        icon: IconData::BOOTSTRAP_SIGN_RAILROAD,
        words: &[MappedWord {
            hanzi: "铁路",
            pinyin: "tiě lù",
            gloss: "railway",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:bus-simple",
        icon: IconData::FONT_AWESOME_SOLID_BUS_SIMPLE,
        words: &[MappedWord {
            hanzi: "公共汽车",
            pinyin: "gōng gòng qì chē",
            gloss: "bus",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:fuel-pump",
        icon: IconData::BOOTSTRAP_FUEL_PUMP,
        words: &[MappedWord {
            hanzi: "加油站",
            pinyin: "jiā yóu zhàn",
            gloss: "filling station",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:train-lightrail-front",
        icon: IconData::BOOTSTRAP_TRAIN_LIGHTRAIL_FRONT,
        words: &[MappedWord {
            hanzi: "轻轨",
            pinyin: "qīng guǐ",
            gloss: "light rail",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:oil-can",
        icon: IconData::FONT_AWESOME_SOLID_OIL_CAN,
        words: &[MappedWord {
            hanzi: "机油",
            pinyin: "jī yóu",
            gloss: "engine oil",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:car-rear",
        icon: IconData::FONT_AWESOME_SOLID_CAR_REAR,
        words: &[MappedWord {
            hanzi: "汽车",
            pinyin: "qì chē",
            gloss: "car",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:train-freight-front-fill",
        icon: IconData::BOOTSTRAP_TRAIN_FREIGHT_FRONT_FILL,
        words: &[MappedWord {
            hanzi: "货车",
            pinyin: "huò chē",
            gloss: "freight wagon",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:taxi-front-fill",
        icon: IconData::BOOTSTRAP_TAXI_FRONT_FILL,
        words: &[MappedWord {
            hanzi: "出租车",
            pinyin: "chū zū chē",
            gloss: "taxi",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:fuel-pump-diesel-fill",
        icon: IconData::BOOTSTRAP_FUEL_PUMP_DIESEL_FILL,
        words: &[MappedWord {
            hanzi: "柴油",
            pinyin: "chái yóu",
            gloss: "diesel fuel",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:sign-turn-slight-left",
        icon: IconData::BOOTSTRAP_SIGN_TURN_SLIGHT_LEFT,
        words: &[MappedWord {
            hanzi: "左转",
            pinyin: "zuǒ zhuǎn",
            gloss: "turn left",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:sign-turn-slight-right",
        icon: IconData::BOOTSTRAP_SIGN_TURN_SLIGHT_RIGHT,
        words: &[MappedWord {
            hanzi: "右转",
            pinyin: "yòu zhuǎn",
            gloss: "turn right",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:stoplights",
        icon: IconData::BOOTSTRAP_STOPLIGHTS,
        words: &[MappedWord {
            hanzi: "交通灯",
            pinyin: "jiāo tōng dēng",
            gloss: "traffic lights",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:plane-up",
        icon: IconData::FONT_AWESOME_SOLID_PLANE_UP,
        words: &[MappedWord {
            hanzi: "飞机",
            pinyin: "fēi jī",
            gloss: "airplane",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:life-preserver",
        icon: IconData::BOOTSTRAP_LIFE_PRESERVER,
        words: &[MappedWord {
            hanzi: "救生圈",
            pinyin: "jiù shēng quān",
            gloss: "life buoy",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:sign-stop",
        icon: IconData::BOOTSTRAP_SIGN_STOP,
        words: &[MappedWord {
            hanzi: "停车",
            pinyin: "tíng chē",
            gloss: "stop",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:rocket-takeoff",
        icon: IconData::BOOTSTRAP_ROCKET_TAKEOFF,
        words: &[MappedWord {
            hanzi: "发射",
            pinyin: "fā shè",
            gloss: "launch",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:bicycle",
        icon: IconData::BOOTSTRAP_BICYCLE,
        words: &[MappedWord {
            hanzi: "自行车",
            pinyin: "zì xíng chē",
            gloss: "bicycle",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:signpost-2",
        icon: IconData::BOOTSTRAP_SIGNPOST_2,
        words: &[MappedWord {
            hanzi: "路标",
            pinyin: "lù biāo",
            gloss: "signpost",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:p-circle",
        icon: IconData::BOOTSTRAP_P_CIRCLE,
        words: &[MappedWord {
            hanzi: "停车场",
            pinyin: "tíng chē chǎng",
            gloss: "parking lot",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "heroicons-outline:truck",
        icon: IconData::HEROICONS_OUTLINE_TRUCK,
        words: &[MappedWord {
            hanzi: "卡车",
            pinyin: "kǎ chē",
            gloss: "truck",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "octicons:container-24",
        icon: IconData::OCTICONS_CONTAINER_24,
        words: &[MappedWord {
            hanzi: "集装箱",
            pinyin: "jí zhuāng xiāng",
            gloss: "shipping container",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "bootstrap:airplane-engines",
        icon: IconData::BOOTSTRAP_AIRPLANE_ENGINES,
        words: &[MappedWord {
            hanzi: "客机",
            pinyin: "kè jī",
            gloss: "passenger plane",
            kind: AssociationKind::Direct,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:gauge-high",
        icon: IconData::FONT_AWESOME_SOLID_GAUGE_HIGH,
        words: &[MappedWord {
            hanzi: "高速",
            pinyin: "gāo sù",
            gloss: "high speed",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "bootstrap:sign-merge-right",
        icon: IconData::BOOTSTRAP_SIGN_MERGE_RIGHT,
        words: &[MappedWord {
            hanzi: "汇合",
            pinyin: "huì hé",
            gloss: "merge",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:diamond-turn-right",
        icon: IconData::FONT_AWESOME_SOLID_DIAMOND_TURN_RIGHT,
        words: &[MappedWord {
            hanzi: "右转",
            pinyin: "yòu zhuǎn",
            gloss: "turn right",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "octicons:container-16",
        icon: IconData::OCTICONS_CONTAINER_16,
        words: &[MappedWord {
            hanzi: "集装箱",
            pinyin: "jí zhuāng xiāng",
            gloss: "container",
            kind: AssociationKind::Conceptual,
        }],
    },
    IconAssociation {
        key: "font-awesome-solid:signs-post",
        icon: IconData::FONT_AWESOME_SOLID_SIGNS_POST,
        words: &[MappedWord {
            hanzi: "路标",
            pinyin: "lù biāo",
            gloss: "road sign",
            kind: AssociationKind::Direct,
        }],
    },
];
