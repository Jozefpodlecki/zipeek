use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use super::{AssociationKind, CatalogueStats, IconWord, domains};

pub fn all_words() -> Vec<IconWord> {
    static WORDS: OnceLock<Vec<IconWord>> = OnceLock::new();
    WORDS.get_or_init(|| {
        domains()
            .flat_map(|domain| domain.iter())
            .flat_map(|association| {
                association.words.iter().map(move |word| IconWord {
                    icon: association.icon,
                    icon_key: association.key,
                    hanzi: word.hanzi,
                    pinyin: word.pinyin,
                    gloss: word.gloss,
                    kind: word.kind,
                })
            })
            .collect()
    })
    .clone()
}

pub fn spellings() -> Vec<&'static str> {
    all_words()
        .into_iter()
        .map(|word| word.hanzi)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

pub fn stats() -> CatalogueStats {
    let words = all_words();
    let direct = words
        .iter()
        .filter(|word| word.kind == AssociationKind::Direct)
        .count();
    let registered_icons = domains().map(|domain| domain.len()).sum::<usize>();
    let unmapped_icons = domains()
        .flat_map(|domain| domain.iter())
        .filter(|entry| entry.words.is_empty())
        .count();
    CatalogueStats {
        registered_icons,
        unmapped_icons,
        icons: words
            .iter()
            .map(|word| word.icon_key)
            .collect::<BTreeSet<_>>()
            .len(),
        words: words
            .iter()
            .map(|word| word.hanzi)
            .collect::<BTreeSet<_>>()
            .len(),
        associations: words.len(),
        direct,
        conceptual: words.len() - direct,
    }
}

pub fn associated(icon: &str, hanzi: &str) -> bool {
    static INDEX: OnceLock<BTreeMap<&'static str, BTreeSet<&'static str>>> = OnceLock::new();
    INDEX
        .get_or_init(|| {
            let mut index = BTreeMap::<&str, BTreeSet<&str>>::new();
            for entry in domains()
                .flat_map(|domain| domain.iter())
                .filter(|entry| !entry.words.is_empty())
            {
                index
                    .entry(entry.key)
                    .or_default()
                    .extend(entry.words.iter().map(|word| word.hanzi));
            }
            index
        })
        .get(icon)
        .is_some_and(|words| words.contains(hanzi))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn associations_are_unique_and_have_readings() {
        let words = all_words();
        let keys: BTreeSet<_> = words
            .iter()
            .map(|word| (word.icon_key, word.hanzi))
            .collect();
        assert_eq!(keys.len(), words.len());
        assert!(
            words
                .iter()
                .all(|word| !word.pinyin.trim().is_empty() && !word.gloss.trim().is_empty())
        );
        assert_eq!(stats().direct + stats().conceptual, stats().associations);
        assert!(stats().words >= 1811);
        assert!(stats().icons >= 1009);
        let unique_icons: BTreeSet<_> = domains()
            .flat_map(|domain| domain.iter())
            .map(|entry| entry.icon)
            .collect();
        assert_eq!(unique_icons.len(), stats().registered_icons);
        assert_eq!(
            stats().icons + stats().unmapped_icons,
            stats().registered_icons
        );
    }
    #[test]
    fn complete_vendor_registry_keeps_unmapped_icons_out_of_words() {
        let entries: Vec<_> = domains().flat_map(|domain| domain.iter()).collect();
        let keys: BTreeSet<_> = entries.iter().map(|entry| entry.key).collect();
        assert_eq!(entries.len(), 8970);
        assert_eq!(keys.len(), entries.len());
        let words = all_words();
        let playable_keys: BTreeSet<_> = words.iter().map(|word| word.icon_key).collect();
        for entry in entries {
            if entry.words.is_empty() {
                assert!(!playable_keys.contains(entry.key));
                assert!(!associated(entry.key, "中国"));
            } else {
                assert!(playable_keys.contains(entry.key));
            }
        }
        assert!(stats().icons >= 1194);
        assert!(stats().words >= 2117);
        assert!(stats().associations >= 2133);
    }

    #[test]
    fn general_mapping_pass_04_associations_are_available() {
        assert!(associated("font-awesome-solid:compass-drafting", "绘图"));
        assert!(associated("font-awesome-solid:tty", "电传"));
        assert!(associated("font-awesome-solid:vial-virus", "病毒学"));
        assert!(associated("lucide:anchor", "下锚"));
        assert!(associated("lucide:armchair", "座椅"));
        assert!(associated("lucide:book-open", "读书人"));
        assert!(associated("lucide:camera", "快照"));
        assert!(associated("lucide:cloud-fog", "迷雾"));
        assert!(associated("lucide:cloud-rain", "雨势"));
        assert!(associated("lucide:crop", "裁切"));
        assert!(associated("lucide:crown", "王权"));
        assert!(associated("lucide:cup-soda", "软饮料"));
        assert!(associated("lucide:dice-5", "色子"));
        assert!(associated("lucide:gift", "赠礼"));
        assert!(associated("lucide:infinity", "无穷大"));
        assert!(associated("lucide:moon", "月色"));
        assert!(associated("lucide:percent", "百分号"));
        assert!(associated("lucide:ruler", "刻度"));
        assert!(associated("lucide:sun", "阳光"));
        assert!(associated("lucide:thermometer", "体温"));
        assert!(associated("lucide:truck", "载货"));
        assert!(associated("lucide:umbrella", "打伞"));
        assert!(associated("lucide:wind", "劲风"));
        assert!(associated("lucide:wrench", "扳钳"));
        assert!(stats().words >= 2303);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_03_associations_are_available() {
        assert!(associated("bootstrap:border-outer", "边框"));
        assert!(associated("bootstrap:usb-c", "接口"));
        assert!(associated("font-awesome-solid:bong", "水烟壶"));
        assert!(associated("font-awesome-solid:dog", "犬只"));
        assert!(associated("font-awesome-solid:drum", "鼓点"));
        assert!(associated("font-awesome-solid:file-audio", "音频"));
        assert!(associated("font-awesome-solid:file-signature", "签署"));
        assert!(associated("font-awesome-solid:gavel", "裁决"));
        assert!(associated("font-awesome-solid:head-side-cough-slash", "止咳"));
        assert!(associated("font-awesome-solid:hospital-user", "病患"));
        assert!(associated("font-awesome-solid:id-card", "证件"));
        assert!(associated("font-awesome-solid:kit-medical", "救急"));
        assert!(associated("font-awesome-solid:microphone-slash", "消音"));
        assert!(associated("font-awesome-solid:school", "校舍"));
        assert!(associated("font-awesome-solid:spoon", "匙"));
        assert!(associated("font-awesome-solid:sun-plant-wilt", "凋谢"));
        assert!(associated("font-awesome-solid:tooth", "牙"));
        assert!(associated("font-awesome-solid:wand-magic", "魔术棒"));
        assert!(associated("font-awesome-solid:warehouse", "货仓"));
        assert!(associated("font-awesome-solid:yin-yang", "太极图"));
        assert!(associated("heroicons-outline:building-office", "办公楼"));
        assert!(associated("lucide:align-center", "对齐"));
        assert!(associated("lucide:arrow-left-right", "双向"));
        assert!(associated("lucide:bed", "床铺"));
        assert!(associated("lucide:bed", "入睡"));
        assert!(associated("lucide:book-open", "阅览"));
        assert!(associated("lucide:building-2", "楼宇"));
        assert!(associated("lucide:calendar", "年月"));
        assert!(associated("lucide:car", "车子"));
        assert!(associated("lucide:clock", "钟表"));
        assert!(associated("lucide:cloud-rain", "淋雨"));
        assert!(associated("lucide:cloud-snow", "飘雪"));
        assert!(associated("lucide:ear", "听觉"));
        assert!(associated("lucide:ear", "耳"));
        assert!(associated("lucide:file-text", "文本"));
        assert!(associated("lucide:folder-lock", "保密"));
        assert!(associated("lucide:globe", "全世界"));
        assert!(associated("lucide:hash", "井号"));
        assert!(associated("lucide:heart", "爱心"));
        assert!(associated("lucide:leaf", "叶"));
        assert!(associated("lucide:meh", "无语"));
        assert!(associated("lucide:minus", "减号"));
        assert!(associated("lucide:monitor-speaker", "音响设备"));
        assert!(associated("lucide:music-2", "乐音"));
        assert!(associated("lucide:phone-outgoing", "呼出"));
        assert!(associated("lucide:smartphone", "手机"));
        assert!(associated("lucide:train", "铁路线"));
        assert!(associated("lucide:wrench", "检修"));
        assert!(associated("octicons:browser-24", "浏览器"));
        assert!(associated("octicons:mirror-24", "镜像"));
        assert!(stats().words >= 2279);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_02_associations_are_available() {
        assert!(associated("font-awesome-solid:bowl-rice", "白米饭"));
        assert!(associated("font-awesome-solid:broom", "扫地"));
        assert!(associated("font-awesome-solid:bucket", "桶"));
        assert!(associated("font-awesome-solid:burger", "汉堡"));
        assert!(associated("font-awesome-solid:cat", "猫咪"));
        assert!(associated("font-awesome-solid:church", "礼拜堂"));
        assert!(associated("font-awesome-solid:dog", "犬"));
        assert!(associated("font-awesome-solid:drum", "鼓声"));
        assert!(associated("font-awesome-solid:elevator", "升降机"));
        assert!(associated("font-awesome-solid:ferry", "轮渡"));
        assert!(associated("font-awesome-solid:hands-clapping", "拍手"));
        assert!(associated("font-awesome-solid:hotel", "旅店"));
        assert!(associated("font-awesome-solid:hot-tub-person", "泡温泉"));
        assert!(associated("font-awesome-solid:image-portrait", "肖像"));
        assert!(associated("font-awesome-solid:locust", "蝗"));
        assert!(associated("font-awesome-solid:mosquito", "蚊"));
        assert!(associated("font-awesome-solid:mug-hot", "马克杯"));
        assert!(associated("font-awesome-solid:person-praying", "祷告"));
        assert!(associated("font-awesome-solid:pills", "药丸"));
        assert!(associated("font-awesome-solid:ring", "指环"));
        assert!(associated("font-awesome-solid:road", "道路"));
        assert!(associated("font-awesome-solid:school", "学堂"));
        assert!(associated("font-awesome-solid:ship", "船只"));
        assert!(associated("font-awesome-solid:shrimp", "大虾"));
        assert!(associated("font-awesome-solid:stairs", "台阶"));
        assert!(associated("font-awesome-solid:taxi", "计程车"));
        assert!(associated("font-awesome-solid:toilet", "坐便器"));
        assert!(associated("font-awesome-solid:traffic-light", "交通灯"));
        assert!(associated("font-awesome-solid:user-doctor", "大夫"));
        assert!(associated("font-awesome-solid:user-nurse", "护理"));
        assert!(associated("font-awesome-solid:vials", "试管"));
        assert!(associated("font-awesome-solid:warehouse", "库房"));
        assert!(associated("font-awesome-solid:wheat-awn", "小麦"));
        assert!(associated("lucide:backpack", "背囊"));
        assert!(associated("lucide:bath", "浴盆"));
        assert!(associated("lucide:bath", "沐浴"));
        assert!(associated("lucide:bed", "睡眠"));
        assert!(associated("lucide:book-open", "书本"));
        assert!(associated("lucide:box", "匣子"));
        assert!(associated("lucide:camera", "照相"));
        assert!(associated("lucide:chef-hat", "厨子"));
        assert!(associated("lucide:code", "程序设计"));
        assert!(associated("lucide:coffee", "咖啡厅"));
        assert!(associated("lucide:droplet", "露珠"));
        assert!(associated("lucide:flame", "烈火"));
        assert!(associated("lucide:flashlight", "电筒"));
        assert!(associated("lucide:gift", "赠送"));
        assert!(associated("lucide:glass-water", "玻璃杯"));
        assert!(associated("lucide:graduation-cap", "学业"));
        assert!(associated("lucide:keyboard", "按键"));
        assert!(associated("lucide:leaf", "叶片"));
        assert!(associated("lucide:magnet", "磁石"));
        assert!(associated("lucide:pencil", "书写"));
        assert!(associated("lucide:pizza", "比萨"));
        assert!(associated("lucide:plane", "客机"));
        assert!(associated("lucide:printer", "印制"));
        assert!(associated("lucide:rectangle-horizontal", "长方形"));
        assert!(associated("lucide:shovel", "铲"));
        assert!(associated("lucide:sprout", "嫩芽"));
        assert!(associated("lucide:sun", "日光"));
        assert!(associated("lucide:sunset", "落日"));
        assert!(associated("lucide:syringe", "针剂"));
        assert!(associated("lucide:tent", "宿营"));
        assert!(associated("lucide:tree-pine", "松"));
        assert!(associated("lucide:wind", "阵风"));
        assert!(associated("lucide:wrench", "扳子"));
        assert!(stats().words >= 2229);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_associations_are_available() {
        assert!(associated("font-awesome-solid:umbrella-beach", "旅游业"));
        assert!(associated("font-awesome-solid:umbrella-beach", "度假"));
        assert!(associated("lucide:mountain-snow", "雪峰"));
        assert!(associated("lucide:mountain-snow", "高山"));
        assert!(associated("lucide:mountain", "登山"));
        assert!(associated("lucide:mountain", "峰"));
        assert!(associated("lucide:baggage-claim", "行囊"));
        assert!(associated("lucide:shirt", "衬衣"));
        assert!(associated("lucide:hammer", "榔头"));
        assert!(associated("lucide:scissors", "剪子"));
        assert!(associated("font-awesome-solid:screwdriver", "改锥"));
        assert!(associated("lucide:credit-card", "贷记卡"));
        assert!(associated("lucide:piggy-bank", "扑满"));
        assert!(associated("font-awesome-solid:palette", "调色盘"));
        assert!(associated("font-awesome-solid:ghost", "幽魂"));
        assert!(associated("font-awesome-solid:bomb", "轰炸"));
        assert!(associated("lucide:headphones", "头戴式耳机"));
        assert!(associated("lucide:recycle", "循环使用"));
        assert!(associated("lucide:carrot", "红萝卜"));
        assert!(associated("lucide:ice-cream", "冰糕"));
        assert!(associated("lucide:sunset", "夕阳"));
        assert!(associated("lucide:moon", "月"));
        assert!(associated("lucide:tree-deciduous", "树木"));
        assert!(associated("lucide:cloud-snow", "白雪"));
        assert!(associated("lucide:thermometer", "温度表"));
        assert!(associated("lucide:syringe", "针管"));
        assert!(associated("font-awesome-solid:lungs", "肺脏"));
        assert!(associated("lucide:magnet", "磁体"));
        assert!(associated("lucide:bus", "公车"));
        assert!(associated("lucide:box", "箱"));
        assert!(associated("lucide:bed", "卧床"));
        assert!(associated("lucide:lamp-desk", "灯"));
        assert!(associated("font-awesome-solid:lightbulb", "灯泡"));
        assert!(associated("lucide:armchair", "椅"));
        assert!(associated("lucide:ticket", "券"));
        assert!(associated("font-awesome-solid:id-card", "身份证"));
        assert!(associated("lucide:shopping-bag", "袋子"));
        assert!(associated("font-awesome-solid:font", "文字"));
        assert!(associated("font-awesome-solid:phone-slash", "挂断"));
        assert!(associated("lucide:zap-off", "断电"));
        assert!(associated("lucide:arrow-up-left", "左上"));
        assert!(associated("lucide:arrow-down-right", "右下"));
        assert!(associated("lucide:arrow-up-right", "右上"));
        assert!(associated("bootstrap:arrow-down-left", "左下"));
        assert!(associated("lucide:check", "打钩"));
        assert!(associated("lucide:egg", "埙"));
        assert!(all_words().iter().any(|word| {
            word.icon_key == "font-awesome-solid:umbrella-beach"
                && word.hanzi == "旅游业"
                && word.kind == AssociationKind::Conceptual
        }));
    }

    #[test]
    fn egg_shape_represents_xun_conceptually() {
        assert!(associated("lucide:egg", "埙"));
        assert!(associated("lucide:egg", "鸡蛋"));
        assert!(all_words().iter().any(|word| {
            word.icon_key == "lucide:egg"
                && word.hanzi == "埙"
                && word.pinyin == "xūn"
                && word.kind == AssociationKind::Conceptual
        }));
    }

    #[test]
    fn expansion_batch_associations_are_present() {
        assert!(associated("lucide:target", "瞄准"));
        assert!(associated("lucide:target", "射击"));
        assert!(associated("lucide:trophy", "获胜"));
        assert!(associated("lucide:trophy", "夺冠"));
        assert!(associated("lucide:flag", "投降"));
        assert!(associated("lucide:heart-handshake", "停战"));
        assert!(associated("lucide:heart-handshake", "休战"));
        assert!(associated("lucide:shield-check", "防御"));
        assert!(associated("lucide:shield-check", "防守"));
        assert!(associated("lucide:plane", "航空公司"));
        assert!(associated("lucide:plane", "登机"));
        assert!(associated("lucide:plane", "降落"));
        assert!(associated("lucide:plane", "机场"));
        assert!(associated("lucide:plane", "飞行员"));
        assert!(associated("lucide:train", "列车"));
        assert!(associated("lucide:train", "铁轨"));
        assert!(associated("lucide:train", "铁道"));
        assert!(associated("lucide:train", "火车票"));
        assert!(associated("lucide:bike", "自行车道"));
        assert!(associated("lucide:bus", "公交站"));
        assert!(associated("lucide:car", "轿车"));
        assert!(associated("lucide:car", "驾驶员"));
        assert!(associated("lucide:car", "驾车"));
        assert!(associated("lucide:calendar", "日程表"));
        assert!(associated("lucide:calendar", "年历"));
        assert!(associated("lucide:calendar", "公历"));
        assert!(associated("lucide:calendar", "农历"));
        assert!(associated("lucide:book-open", "教科书"));
        assert!(associated("lucide:book-open", "书籍"));
        assert!(associated("lucide:book-open", "阅读"));
        assert!(associated("lucide:book-open", "课文"));
        assert!(associated("lucide:graduation-cap", "毕业生"));
        assert!(associated("lucide:graduation-cap", "学位"));
        assert!(associated("lucide:graduation-cap", "学士"));
        assert!(associated("lucide:graduation-cap", "硕士"));
        assert!(associated("lucide:graduation-cap", "博士"));
        assert!(associated("lucide:mic", "录音机"));
        assert!(associated("lucide:mic", "录制"));
        assert!(associated("lucide:mail", "邮政"));
        assert!(associated("lucide:mail", "邮局"));
        assert!(associated("lucide:mail", "邮票"));
        assert!(associated("lucide:mail", "邮包"));
        assert!(associated("lucide:camera", "摄影"));
        assert!(associated("lucide:camera", "摄影师"));
        assert!(associated("lucide:cloud-rain", "暴雨"));
        assert!(associated("lucide:cloud-rain", "阵雨"));
        assert!(associated("lucide:cloud-rain", "小雨"));
        assert!(associated("lucide:cloud-rain", "大雨"));
        assert!(associated("lucide:mountain", "山脉"));
        assert!(associated("lucide:mountain", "山顶"));
    }

    #[test]
    fn second_fifty_word_batch_is_present() {
        assert!(associated("lucide:shirt", "长袖"));
        assert!(associated("lucide:shirt", "外套"));
        assert!(associated("lucide:shirt", "制服"));
        assert!(associated("lucide:glasses", "老花镜"));
        assert!(associated("lucide:glasses", "墨镜"));
        assert!(associated("lucide:bed", "床单"));
        assert!(associated("lucide:bed", "枕头"));
        assert!(associated("lucide:bed", "被子"));
        assert!(associated("lucide:bath", "洗浴"));
        assert!(associated("lucide:box", "纸箱"));
        assert!(associated("font-awesome-solid:dog", "猎犬"));
        assert!(associated("font-awesome-solid:dog", "牧羊犬"));
        assert!(associated("font-awesome-solid:cat", "家猫"));
        assert!(associated("font-awesome-solid:horse", "赛马"));
        assert!(associated("font-awesome-solid:horse", "骏马"));
        assert!(associated("font-awesome-solid:cow", "公牛"));
        assert!(associated("font-awesome-solid:cow", "小牛"));
        assert!(associated("font-awesome-solid:fish", "金鱼"));
        assert!(associated("font-awesome-solid:fish", "鲤鱼"));
        assert!(associated("lucide:bug", "甲虫"));
        assert!(associated("lucide:bug", "瓢虫"));
        assert!(associated("lucide:flower", "花瓣"));
        assert!(associated("lucide:flower", "花蕾"));
        assert!(associated("lucide:tree-deciduous", "树枝"));
        assert!(associated("lucide:tree-deciduous", "树干"));
        assert!(associated("lucide:grape", "葡萄园"));
        assert!(associated("lucide:egg", "煎蛋"));
        assert!(associated("lucide:drumstick", "鸡翅"));
        assert!(associated("lucide:chef-hat", "厨艺"));
        assert!(associated("lucide:refrigerator", "冷冻"));
        assert!(associated("lucide:coffee", "咖啡豆"));
        assert!(associated("lucide:coffee", "咖啡馆"));
        assert!(associated("lucide:glass-water", "饮用水"));
        assert!(associated("lucide:cloud-snow", "暴雪"));
        assert!(associated("lucide:wind", "强风"));
        assert!(associated("lucide:thermometer", "高温"));
        assert!(associated("lucide:thermometer", "低温"));
        assert!(associated("lucide:flame", "火灾"));
        assert!(associated("lucide:mountain", "山坡"));
        assert!(associated("lucide:waves", "海潮"));
        assert!(associated("lucide:book-open", "读者"));
        assert!(associated("lucide:book-open", "读物"));
        assert!(associated("lucide:keyboard", "键入"));
        assert!(associated("lucide:mail", "邮递员"));
        assert!(associated("lucide:camera", "照相馆"));
        assert!(associated("lucide:scissors", "裁缝"));
        assert!(associated("lucide:phone", "热线"));
        assert!(associated("lucide:cloud-fog", "浓雾"));
        assert!(associated("lucide:wind", "海风"));
        assert!(associated("lucide:book-open", "小说"));
    }

    #[test]
    fn two_hundred_icon_batch_is_present() {
        assert!(associated("lucide:swords", "进攻"));
        assert!(associated("lucide:swords", "攻击"));
        assert!(associated("font-awesome-solid:locust", "蝗虫"));
        assert!(associated("font-awesome-solid:mosquito", "蚊子"));
        assert!(associated("font-awesome-solid:paw", "爪印"));
        assert!(associated("font-awesome-solid:kiwi-bird", "几维鸟"));
        assert!(associated("lucide:leaf", "叶子"));
        assert!(associated("lucide:sprout", "幼苗"));
        assert!(associated("font-awesome-solid:bread-slice", "面包片"));
        assert!(associated("font-awesome-solid:pepper-hot", "辣椒"));
        assert!(associated("font-awesome-solid:bowl-rice", "米饭"));
        assert!(associated("font-awesome-solid:jar", "罐子"));
        assert!(associated("font-awesome-solid:blender", "搅拌机"));
        assert!(associated("font-awesome-solid:kitchen-set", "炊具"));
        assert!(associated("font-awesome-solid:bacon", "培根"));
        assert!(associated("font-awesome-solid:burger", "汉堡包"));
        assert!(associated("lucide:martini", "鸡尾酒"));
        assert!(associated("font-awesome-solid:champagne-glasses", "香槟"));
        assert!(associated("lucide:cigarette", "香烟"));
        assert!(associated("lucide:air-vent", "通风口"));
        assert!(associated("font-awesome-solid:toilet", "马桶"));
        assert!(associated("font-awesome-solid:toilet-paper", "卫生纸"));
        assert!(associated("font-awesome-solid:broom", "扫帚"));
        assert!(associated("font-awesome-solid:bucket", "水桶"));
        assert!(associated("font-awesome-solid:rug", "地毯"));
        assert!(associated("font-awesome-solid:pump-soap", "洗手液"));
        assert!(associated("font-awesome-solid:mitten", "连指手套"));
        assert!(associated("font-awesome-solid:user-tie", "领带"));
        assert!(associated("font-awesome-solid:vest", "背心"));
        assert!(associated("font-awesome-solid:ring", "戒指"));
        assert!(associated("font-awesome-solid:gem", "宝石"));
        assert!(associated("font-awesome-solid:tooth", "牙齿"));
        assert!(associated("font-awesome-solid:lungs", "肺"));
        assert!(associated("font-awesome-solid:brain", "大脑"));
        assert!(associated("font-awesome-solid:hand-fist", "拳头"));
        assert!(associated("font-awesome-solid:hand-point-up", "食指"));
        assert!(associated(
            "font-awesome-solid:person-breastfeeding",
            "哺乳"
        ));
        assert!(associated("font-awesome-solid:person-pregnant", "怀孕"));
        assert!(associated("font-awesome-solid:stethoscope", "听诊器"));
        assert!(associated("font-awesome-solid:pills", "药片"));
        assert!(associated("font-awesome-solid:bandage", "绷带"));
        assert!(associated("font-awesome-solid:wheelchair", "轮椅"));
        assert!(associated("font-awesome-solid:truck-medical", "救护车"));
        assert!(associated("font-awesome-solid:mask-face", "口罩"));
        assert!(associated("font-awesome-solid:virus", "病毒"));
        assert!(associated("font-awesome-solid:tractor", "拖拉机"));
        assert!(associated("font-awesome-solid:motorcycle", "摩托车"));
        assert!(associated("font-awesome-solid:helicopter", "直升机"));
        assert!(associated("font-awesome-solid:taxi", "出租车"));
        assert!(associated("font-awesome-solid:trailer", "拖车"));
        assert!(associated("font-awesome-solid:traffic-light", "红绿灯"));
        assert!(associated("font-awesome-solid:road", "公路"));
        assert!(associated("font-awesome-solid:bridge", "桥梁"));
        assert!(associated("font-awesome-solid:church", "教堂"));
        assert!(associated("font-awesome-solid:mosque", "清真寺"));
        assert!(associated("font-awesome-solid:synagogue", "犹太会堂"));
        assert!(associated("font-awesome-solid:torii-gate", "鸟居"));
        assert!(associated("font-awesome-solid:archway", "拱门"));
        assert!(associated("font-awesome-solid:warehouse", "仓库"));
        assert!(associated("font-awesome-solid:school", "学校"));
        assert!(associated("font-awesome-solid:dungeon", "地牢"));
        assert!(associated("font-awesome-solid:monument", "纪念碑"));
        assert!(associated("font-awesome-solid:igloo", "冰屋"));
        assert!(associated("font-awesome-solid:city", "都市"));
        assert!(associated("font-awesome-solid:volcano", "火山"));
        assert!(associated("font-awesome-solid:water-ladder", "游泳池"));
        assert!(associated("font-awesome-solid:umbrella-beach", "海滩"));
        assert!(associated("lucide:trees", "树林"));
        assert!(associated("lucide:sunrise", "日出"));
        assert!(associated("lucide:sunset", "日落"));
        assert!(associated("font-awesome-solid:meteor", "流星"));
        assert!(associated("font-awesome-solid:icicles", "冰柱"));
        assert!(associated("lucide:flask-round", "烧瓶"));
        assert!(associated("lucide:octagon", "八边形"));
        assert!(associated("font-awesome-solid:weight-scale", "体重秤"));
        assert!(associated("font-awesome-solid:ruler-combined", "直角尺"));
        assert!(associated("font-awesome-solid:baseball", "棒球"));
        assert!(associated(
            "font-awesome-solid:table-tennis-paddle-ball",
            "乒乓球"
        ));
        assert!(associated("font-awesome-solid:volleyball", "排球"));
        assert!(associated("font-awesome-solid:bowling-ball", "保龄球"));
        assert!(associated("font-awesome-solid:golf-ball-tee", "高尔夫球"));
        assert!(associated("font-awesome-solid:person-hiking", "徒步旅行"));
        assert!(associated("font-awesome-solid:stopwatch", "秒表"));
        assert!(associated("font-awesome-solid:guitar", "吉他"));
        assert!(associated("lucide:music-2", "音符"));
        assert!(associated("font-awesome-solid:screwdriver", "螺丝刀"));
        assert!(associated("font-awesome-solid:toolbox", "工具箱"));
        assert!(associated("font-awesome-solid:life-ring", "救生圈"));
        assert!(associated("lucide:lock", "挂锁"));
        assert!(associated("font-awesome-solid:fax", "传真机"));
        assert!(associated("font-awesome-solid:pager", "寻呼机"));
        assert!(associated("font-awesome-solid:walkie-talkie", "对讲机"));
        assert!(associated("font-awesome-solid:vr-cardboard", "虚拟现实"));
        assert!(associated("font-awesome-solid:satellite-dish", "天线"));
        assert!(associated(
            "font-awesome-solid:hands-asl-interpreting",
            "手语"
        ));
        assert!(associated("font-awesome-solid:quote-left", "引号"));
        assert!(associated("font-awesome-solid:sack-dollar", "钱袋"));
        assert!(associated("font-awesome-solid:money-check", "支票"));
        assert!(associated("font-awesome-solid:stamp", "印章"));
        assert!(associated("font-awesome-solid:file-invoice", "发票"));
        assert!(associated("lucide:swiss-franc", "瑞士法郎"));
        assert!(associated("font-awesome-solid:money-bill-transfer", "汇款"));
        assert!(associated("font-awesome-solid:book-atlas", "地图册"));
        assert!(associated("font-awesome-solid:book-bible", "圣经"));
        assert!(associated("font-awesome-solid:book-quran", "古兰经"));
        assert!(associated("lucide:file-question", "试题"));
        assert!(associated("lucide:library", "图书馆"));
        assert!(associated("font-awesome-solid:box-open", "开箱"));
        assert!(associated("font-awesome-solid:store-slash", "停业"));
        assert!(associated("lucide:move", "移动"));
        assert!(associated("lucide:rotate-cw", "顺时针"));
        assert!(associated("lucide:rotate-ccw", "逆时针"));
        assert!(associated("lucide:align-left", "左对齐"));
        assert!(associated("lucide:align-center", "居中"));
        assert!(associated("lucide:align-right", "右对齐"));
        assert!(associated("lucide:skip-forward", "跳过"));
        assert!(associated("lucide:rewind", "倒带"));
        assert!(associated("lucide:fast-forward", "快进"));
        assert!(associated("font-awesome-solid:face-surprise", "惊讶"));
        assert!(associated("font-awesome-solid:face-tired", "疲惫"));
        assert!(associated("font-awesome-solid:face-sad-tear", "流泪"));
        assert!(associated("font-awesome-solid:face-flushed", "脸红"));
        assert!(associated("font-awesome-solid:face-kiss", "亲吻"));
        assert!(associated("font-awesome-solid:face-dizzy", "头晕"));
        assert!(associated("font-awesome-solid:face-grimace", "鬼脸"));
        assert!(associated("font-awesome-solid:face-grin-stars", "兴奋"));
        assert!(associated("font-awesome-solid:face-grin-tongue", "吐舌头"));
        assert!(associated("font-awesome-solid:feather", "羽毛"));
        assert!(associated("font-awesome-solid:mortar-pestle", "研钵"));
        assert!(associated("font-awesome-solid:lightbulb", "电灯泡"));
        assert!(associated("font-awesome-solid:jug-detergent", "洗衣液"));
        assert!(associated("font-awesome-solid:mattress-pillow", "床垫"));
        assert!(associated("font-awesome-solid:suitcase-rolling", "拉杆箱"));
        assert!(associated("font-awesome-solid:house-chimney", "烟囱"));
        assert!(associated("font-awesome-solid:person-booth", "投票站"));
        assert!(associated("font-awesome-solid:elevator", "电梯"));
        assert!(associated("font-awesome-solid:stairs", "楼梯"));
        assert!(associated("font-awesome-solid:vihara", "寺院"));
        assert!(associated("font-awesome-solid:smog", "烟雾"));
        assert!(associated("font-awesome-solid:hurricane", "飓风"));
        assert!(associated(
            "font-awesome-solid:square-root-variable",
            "根号"
        ));
        assert!(associated("font-awesome-solid:subscript", "下标"));
        assert!(associated("font-awesome-solid:superscript", "上标"));
        assert!(associated("font-awesome-solid:less-than", "小于"));
        assert!(associated("font-awesome-solid:greater-than", "大于"));
        assert!(associated("font-awesome-solid:plus-minus", "正负号"));
        assert!(associated("font-awesome-solid:chart-line", "折线图"));
        assert!(associated("font-awesome-solid:flag-checkered", "终点"));
        assert!(associated("font-awesome-solid:person-praying", "祈祷"));
        assert!(associated("font-awesome-solid:person-falling", "跌倒"));
        assert!(associated("font-awesome-solid:person-drowning", "溺水"));
        assert!(associated("font-awesome-solid:weight-hanging", "砝码"));
        assert!(associated("font-awesome-solid:car-battery", "蓄电池"));
        assert!(associated("font-awesome-solid:oil-well", "油井"));
        assert!(associated("font-awesome-solid:sim-card", "手机卡"));
        assert!(associated("font-awesome-solid:sd-card", "存储卡"));
        assert!(associated("font-awesome-solid:memory", "内存"));
        assert!(associated("font-awesome-solid:file-export", "导出"));
        assert!(associated("font-awesome-solid:file-import", "导入"));
        assert!(associated("font-awesome-solid:envelopes-bulk", "群发"));
        assert!(associated("font-awesome-solid:microphone-slash", "静音"));
        assert!(associated("font-awesome-solid:braille", "盲文"));
        assert!(associated("font-awesome-solid:rupee-sign", "卢比"));
        assert!(associated("font-awesome-solid:ruble-sign", "卢布"));
        assert!(associated("font-awesome-solid:won-sign", "韩元"));
        assert!(associated("font-awesome-solid:lira-sign", "里拉"));
        assert!(associated("font-awesome-solid:baht-sign", "泰铢"));
        assert!(associated("font-awesome-solid:peso-sign", "比索"));
        assert!(associated("font-awesome-solid:vault", "金库"));
        assert!(associated("font-awesome-solid:file-contract", "契约"));
        assert!(associated("font-awesome-solid:file-signature", "签字"));
        assert!(associated("font-awesome-solid:book-open-reader", "朗读"));
        assert!(associated("font-awesome-solid:clipboard-question", "问卷"));
        assert!(associated("font-awesome-solid:section", "章节"));
        assert!(associated("font-awesome-solid:diagram-project", "流程图"));
        assert!(associated("font-awesome-solid:bezier-curve", "曲线"));
        assert!(associated("font-awesome-solid:draw-polygon", "多边形"));
        assert!(associated("font-awesome-solid:face-grin-wink", "眨眼"));
        assert!(associated("font-awesome-solid:hands-clapping", "鼓掌"));
        assert!(associated("lipis-flag-icons-4-x-3:cn", "中国"));
        assert!(associated("lipis-flag-icons-4-x-3:gb", "英国"));
        assert!(associated("lipis-flag-icons-4-x-3:us", "美国"));
        assert!(associated("lipis-flag-icons-4-x-3:jp", "日本"));
        assert!(associated("lipis-flag-icons-4-x-3:kr", "韩国"));
        assert!(associated("lipis-flag-icons-4-x-3:ca", "加拿大"));
        assert!(associated("lipis-flag-icons-4-x-3:au", "澳大利亚"));
        assert!(associated("lipis-flag-icons-4-x-3:nz", "新西兰"));
        assert!(associated("lipis-flag-icons-4-x-3:fr", "法国"));
        assert!(associated("lipis-flag-icons-4-x-3:de", "德国"));
        assert!(associated("lipis-flag-icons-4-x-3:it", "意大利"));
        assert!(associated("lipis-flag-icons-4-x-3:es", "西班牙"));
        assert!(associated("lipis-flag-icons-4-x-3:pt", "葡萄牙"));
        assert!(associated("lipis-flag-icons-4-x-3:br", "巴西"));
        assert!(associated("lipis-flag-icons-4-x-3:mx", "墨西哥"));
        assert!(associated("lipis-flag-icons-4-x-3:in", "印度"));
        assert!(associated("lipis-flag-icons-4-x-3:th", "泰国"));
        assert!(associated("lipis-flag-icons-4-x-3:vn", "越南"));
        assert!(associated("lipis-flag-icons-4-x-3:sg", "新加坡"));
        assert!(associated("lipis-flag-icons-4-x-3:my", "马来西亚"));
        assert!(associated("lipis-flag-icons-4-x-3:id", "印度尼西亚"));
        assert!(associated("lipis-flag-icons-4-x-3:za", "南非"));
    }

    #[test]
    fn second_two_hundred_icon_batch_is_present() {
        assert!(associated("font-awesome-solid:horse-head", "马头"));
        assert!(associated("font-awesome-solid:fish-fins", "鱼鳍"));
        assert!(associated("font-awesome-solid:wheat-awn", "麦穗"));
        assert!(associated("font-awesome-solid:cannabis", "大麻"));
        assert!(associated("font-awesome-solid:bottle-water", "瓶装水"));
        assert!(associated(
            "font-awesome-solid:spray-can-sparkles",
            "清洁剂"
        ));
        assert!(associated("font-awesome-solid:hand-middle-finger", "中指"));
        assert!(associated("font-awesome-solid:capsules", "胶囊"));
        assert!(associated("font-awesome-solid:notes-medical", "病历"));
        assert!(associated("font-awesome-solid:prescription", "处方"));
        assert!(associated("font-awesome-solid:bacteria", "细菌"));
        assert!(associated("font-awesome-solid:train-tram", "有轨电车"));
        assert!(associated("font-awesome-solid:ferry", "渡船"));
        assert!(associated("font-awesome-solid:truck-pickup", "皮卡"));
        assert!(associated("font-awesome-solid:road-barrier", "路障"));
        assert!(associated("font-awesome-solid:car-burst", "车祸"));
        assert!(associated("font-awesome-solid:train-subway", "地下铁"));
        assert!(associated("font-awesome-solid:charging-station", "充电站"));
        assert!(associated("font-awesome-solid:snowplow", "扫雪车"));
        assert!(associated("font-awesome-solid:truck-monster", "越野车"));
        assert!(associated("font-awesome-solid:truck-moving", "搬家"));
        assert!(associated("font-awesome-solid:truck-ramp-box", "装卸"));
        assert!(associated("font-awesome-solid:jet-fighter", "战斗机"));
        assert!(associated("font-awesome-solid:shuttle-space", "航天飞机"));
        assert!(associated("font-awesome-solid:parachute-box", "空投"));
        assert!(associated("font-awesome-solid:house-medical", "诊所"));
        assert!(associated("font-awesome-solid:restroom", "公厕"));
        assert!(associated("font-awesome-solid:house-flag", "大使馆"));
        assert!(associated("font-awesome-solid:tower-observation", "瞭望塔"));
        assert!(associated("font-awesome-solid:mound", "土堆"));
        assert!(associated("font-awesome-solid:cloud-bolt", "雷暴"));
        assert!(associated("font-awesome-solid:radiation", "放射性"));
        assert!(associated("font-awesome-solid:atom", "原子"));
        assert!(associated("font-awesome-solid:cube", "立方体"));
        assert!(associated("font-awesome-solid:chess-queen", "王后"));
        assert!(associated("font-awesome-solid:chess-knight", "骑士"));
        assert!(associated("font-awesome-solid:masks-theater", "戏剧"));
        assert!(associated("font-awesome-solid:holly-berry", "冬青"));
        assert!(associated("font-awesome-solid:candy-cane", "糖果"));
        assert!(associated("font-awesome-solid:hat-wizard", "魔法师"));
        assert!(associated("font-awesome-solid:wand-magic", "魔杖"));
        assert!(associated("font-awesome-solid:person-cane", "老人"));
        assert!(associated("font-awesome-solid:person-shelter", "避难"));
        assert!(associated(
            "font-awesome-solid:person-walking-with-cane",
            "盲人"
        ));
        assert!(associated("font-awesome-solid:people-carry-box", "搬运"));
        assert!(associated("font-awesome-solid:people-roof", "家庭成员"));
        assert!(associated("font-awesome-solid:child", "小孩"));
        assert!(associated("font-awesome-solid:baby-carriage", "婴儿车"));
        assert!(associated(
            "font-awesome-solid:person-military-pointing",
            "指挥官"
        ));
        assert!(associated(
            "font-awesome-solid:person-military-rifle",
            "士兵"
        ));
        assert!(associated("font-awesome-solid:person-rifle", "步兵"));
        assert!(associated("font-awesome-solid:gun", "手枪"));
        assert!(associated("font-awesome-solid:bomb", "炸弹"));
        assert!(associated("font-awesome-solid:helmet-un", "钢盔"));
        assert!(associated("font-awesome-solid:explosion", "爆炸"));
        assert!(associated("font-awesome-solid:land-mine-on", "地雷"));
        assert!(associated("font-awesome-solid:trowel", "泥铲"));
        assert!(associated("font-awesome-solid:trowel-bricks", "砌砖"));
        assert!(associated("lucide:link", "链条"));
        assert!(associated("font-awesome-solid:pen-nib", "笔尖"));
        assert!(associated("font-awesome-solid:code-branch", "分支"));
        assert!(associated("font-awesome-solid:code-commit", "提交"));
        assert!(associated("font-awesome-solid:code-merge", "合并"));
        assert!(associated("font-awesome-solid:satellite", "卫星"));
        assert!(associated("font-awesome-solid:file-audio", "音频文件"));
        assert!(associated("font-awesome-solid:file-code", "源代码"));
        assert!(associated("font-awesome-solid:headset", "客服"));
        assert!(associated("font-awesome-solid:tower-cell", "基站"));
        assert!(associated("font-awesome-solid:barcode", "条形码"));
        assert!(associated("font-awesome-solid:comment-dots", "省略号"));
        assert!(associated("font-awesome-solid:comment-slash", "禁言"));
        assert!(associated("font-awesome-solid:inbox", "收件箱"));
        assert!(associated("font-awesome-solid:phone-slash", "拒接"));
        assert!(associated("font-awesome-solid:ear-deaf", "耳聋"));
        assert!(associated("font-awesome-solid:hands-bound", "捆绑"));
        assert!(associated("font-awesome-solid:handshake", "握手"));
        assert!(associated("font-awesome-solid:handshake-slash", "毁约"));
        assert!(associated("font-awesome-solid:hand-holding-dollar", "捐款"));
        assert!(associated("font-awesome-solid:dong-sign", "越南盾"));
        assert!(associated("font-awesome-solid:tenge-sign", "坚戈"));
        assert!(associated("font-awesome-solid:franc-sign", "法郎"));
        assert!(associated("font-awesome-solid:receipt", "收据"));
        assert!(associated("font-awesome-solid:file-invoice-dollar", "账单"));
        assert!(associated("font-awesome-solid:building-columns", "银行"));
        assert!(associated("font-awesome-solid:scale-unbalanced", "不平衡"));
        assert!(associated("font-awesome-solid:landmark-dome", "议会"));
        assert!(associated("font-awesome-solid:cart-flatbed", "平板车"));
        assert!(associated("font-awesome-solid:boxes-stacked", "库存"));
        assert!(associated("font-awesome-solid:truck-fast", "快递"));
        assert!(associated("font-awesome-solid:book-journal-whills", "日志"));
        assert!(associated("font-awesome-solid:font", "字体"));
        assert!(associated("font-awesome-solid:italic", "斜体"));
        assert!(associated("font-awesome-solid:bold", "粗体"));
        assert!(associated("font-awesome-solid:underline", "下划线"));
        assert!(associated("font-awesome-solid:paragraph", "段落"));
        assert!(associated("font-awesome-solid:clipboard-check", "核对"));
        assert!(associated("font-awesome-solid:file-pen", "文稿"));
        assert!(associated("font-awesome-solid:signature", "签名"));
        assert!(associated(
            "font-awesome-solid:arrow-right-to-bracket",
            "登录"
        ));
        assert!(associated("font-awesome-solid:circle-half-stroke", "半圆"));
        assert!(associated(
            "font-awesome-solid:circle-exclamation",
            "感叹号"
        ));
        assert!(associated("font-awesome-solid:at", "艾特"));
        assert!(associated("font-awesome-solid:copyright", "版权"));
        assert!(associated("font-awesome-solid:registered", "注册商标"));
        assert!(associated("font-awesome-solid:trademark", "商标"));
        assert!(associated("font-awesome-solid:peace", "和平"));
        assert!(associated("font-awesome-solid:yin-yang", "阴阳"));
        assert!(associated("font-awesome-solid:star-of-david", "六芒星"));
        assert!(associated("font-awesome-solid:star-and-crescent", "星月"));
        assert!(associated("font-awesome-solid:cross", "十字架"));
        assert!(associated("font-awesome-solid:om", "唵"));
        assert!(associated("font-awesome-solid:khanda", "锡克教"));
        assert!(associated("font-awesome-solid:menorah", "烛台"));
        assert!(associated("font-awesome-solid:face-frown", "皱眉"));
        assert!(associated(
            "font-awesome-solid:face-grin-beam-sweat",
            "尴尬"
        ));
        assert!(associated("font-awesome-solid:face-grin-hearts", "爱慕"));
        assert!(associated(
            "font-awesome-solid:face-kiss-wink-heart",
            "飞吻"
        ));
        assert!(associated("font-awesome-solid:face-rolling-eyes", "翻白眼"));
        assert!(associated("lipis-flag-icons-4-x-3:eg", "埃及"));
        assert!(associated("lipis-flag-icons-4-x-3:gr", "希腊"));
        assert!(associated("lipis-flag-icons-4-x-3:ch", "瑞士"));
        assert!(associated("lipis-flag-icons-4-x-3:se", "瑞典"));
        assert!(associated("lipis-flag-icons-4-x-3:no", "挪威"));
        assert!(associated("lipis-flag-icons-4-x-3:fi", "芬兰"));
        assert!(associated("lipis-flag-icons-4-x-3:is", "冰岛"));
        assert!(associated("lipis-flag-icons-4-x-3:ie", "爱尔兰"));
        assert!(associated("lipis-flag-icons-4-x-3:ke", "肯尼亚"));
        assert!(associated("lipis-flag-icons-4-x-3:ar", "阿根廷"));
        assert!(associated("lipis-flag-icons-4-x-3:cl", "智利"));
        assert!(associated("lipis-flag-icons-4-x-3:tr", "土耳其"));
        assert!(associated("lipis-flag-icons-4-x-3:il", "以色列"));
        assert!(associated("lipis-flag-icons-4-x-3:sa", "沙特阿拉伯"));
        assert!(associated("lipis-flag-icons-4-x-3:at", "奥地利"));
        assert!(associated("lipis-flag-icons-4-x-3:be", "比利时"));
        assert!(associated("lipis-flag-icons-4-x-3:nl", "荷兰"));
        assert!(associated("lipis-flag-icons-4-x-3:dk", "丹麦"));
        assert!(associated("lipis-flag-icons-4-x-3:pl", "波兰"));
        assert!(associated("lipis-flag-icons-4-x-3:cz", "捷克"));
        assert!(associated("lipis-flag-icons-4-x-3:sk", "斯洛伐克"));
        assert!(associated("lipis-flag-icons-4-x-3:hu", "匈牙利"));
        assert!(associated("lipis-flag-icons-4-x-3:ro", "罗马尼亚"));
        assert!(associated("lipis-flag-icons-4-x-3:bg", "保加利亚"));
        assert!(associated("lipis-flag-icons-4-x-3:hr", "克罗地亚"));
        assert!(associated("lipis-flag-icons-4-x-3:rs", "塞尔维亚"));
        assert!(associated("lipis-flag-icons-4-x-3:si", "斯洛文尼亚"));
        assert!(associated("lipis-flag-icons-4-x-3:ua", "乌克兰"));
        assert!(associated("lipis-flag-icons-4-x-3:by", "白俄罗斯"));
        assert!(associated("lipis-flag-icons-4-x-3:ru", "俄罗斯"));
        assert!(associated("lipis-flag-icons-4-x-3:ee", "爱沙尼亚"));
        assert!(associated("lipis-flag-icons-4-x-3:lv", "拉脱维亚"));
        assert!(associated("lipis-flag-icons-4-x-3:lt", "立陶宛"));
        assert!(associated("lipis-flag-icons-4-x-3:lu", "卢森堡"));
        assert!(associated("lipis-flag-icons-4-x-3:mt", "马耳他"));
        assert!(associated("lipis-flag-icons-4-x-3:cy", "塞浦路斯"));
        assert!(associated("lipis-flag-icons-4-x-3:kz", "哈萨克斯坦"));
        assert!(associated("lipis-flag-icons-4-x-3:uz", "乌兹别克斯坦"));
        assert!(associated("lipis-flag-icons-4-x-3:mn", "蒙古国"));
        assert!(associated("lipis-flag-icons-4-x-3:np", "尼泊尔"));
        assert!(associated("lipis-flag-icons-4-x-3:pk", "巴基斯坦"));
        assert!(associated("lipis-flag-icons-4-x-3:bd", "孟加拉国"));
        assert!(associated("lipis-flag-icons-4-x-3:lk", "斯里兰卡"));
        assert!(associated("lipis-flag-icons-4-x-3:mm", "缅甸"));
        assert!(associated("lipis-flag-icons-4-x-3:kh", "柬埔寨"));
        assert!(associated("lipis-flag-icons-4-x-3:la", "老挝"));
        assert!(associated("lipis-flag-icons-4-x-3:ph", "菲律宾"));
        assert!(associated("lipis-flag-icons-4-x-3:qa", "卡塔尔"));
        assert!(associated("lipis-flag-icons-4-x-3:om", "阿曼"));
        assert!(associated("lipis-flag-icons-4-x-3:ir", "伊朗"));
        assert!(associated("lipis-flag-icons-4-x-3:iq", "伊拉克"));
        assert!(associated("lipis-flag-icons-4-x-3:jo", "约旦"));
        assert!(associated("lipis-flag-icons-4-x-3:lb", "黎巴嫩"));
        assert!(associated("lipis-flag-icons-4-x-3:sy", "叙利亚"));
        assert!(associated("lipis-flag-icons-4-x-3:ye", "也门"));
        assert!(associated("lipis-flag-icons-4-x-3:ma", "摩洛哥"));
        assert!(associated("lipis-flag-icons-4-x-3:dz", "阿尔及利亚"));
        assert!(associated("lipis-flag-icons-4-x-3:tn", "突尼斯"));
        assert!(associated("lipis-flag-icons-4-x-3:ly", "利比亚"));
        assert!(associated("lipis-flag-icons-4-x-3:sd", "苏丹"));
        assert!(associated("lipis-flag-icons-4-x-3:et", "埃塞俄比亚"));
        assert!(associated("lipis-flag-icons-4-x-3:ng", "尼日利亚"));
        assert!(associated("lipis-flag-icons-4-x-3:gh", "加纳"));
        assert!(associated("lipis-flag-icons-4-x-3:tz", "坦桑尼亚"));
        assert!(associated("lipis-flag-icons-4-x-3:ug", "乌干达"));
        assert!(associated("lipis-flag-icons-4-x-3:zm", "赞比亚"));
        assert!(associated("lipis-flag-icons-4-x-3:zw", "津巴布韦"));
        assert!(associated("lipis-flag-icons-4-x-3:ao", "安哥拉"));
        assert!(associated("lipis-flag-icons-4-x-3:mz", "莫桑比克"));
        assert!(associated("lipis-flag-icons-4-x-3:na", "纳米比亚"));
        assert!(associated("lipis-flag-icons-4-x-3:bw", "博茨瓦纳"));
        assert!(associated("lipis-flag-icons-4-x-3:mg", "马达加斯加"));
        assert!(associated("lipis-flag-icons-4-x-3:pe", "秘鲁"));
        assert!(associated("lipis-flag-icons-4-x-3:co", "哥伦比亚"));
        assert!(associated("lipis-flag-icons-4-x-3:ve", "委内瑞拉"));
        assert!(associated("lipis-flag-icons-4-x-3:ec", "厄瓜多尔"));
        assert!(associated("lipis-flag-icons-4-x-3:bo", "玻利维亚"));
        assert!(associated("lipis-flag-icons-4-x-3:uy", "乌拉圭"));
        assert!(associated("lipis-flag-icons-4-x-3:py", "巴拉圭"));
    }

    #[test]
    fn third_icon_expansion_has_representative_domain_associations() {
        assert!(associated("font-awesome-solid:faucet", "水龙头"));
        assert!(associated("bootstrap:ladder", "梯子"));
        assert!(associated("bootstrap:outlet", "电源插座"));
        assert!(associated("font-awesome-solid:user-nurse", "护士"));
        assert!(associated("font-awesome-solid:user-doctor", "医生"));
        assert!(associated("font-awesome-solid:user-astronaut", "宇航员"));
        assert!(associated("font-awesome-solid:pen-fancy", "钢笔"));
        assert!(associated("bootstrap:device-ssd", "固态硬盘"));
        assert!(associated("bootstrap:intersect", "交集"));
        assert!(associated("bootstrap:sign-intersection-y", "岔路"));
        assert!(associated("font-awesome-solid:earth-oceania", "大洋洲"));
        assert!(associated("font-awesome-solid:people-line", "排队"));
    }
    #[test]
    fn vendor_audited_associations_are_available() {
        assert!(associated("bootstrap:balloon", "气球"));
        assert!(associated("bootstrap:binoculars", "双筒望远镜"));
        assert!(associated("bootstrap:bookshelf", "书架"));
        assert!(associated("bootstrap:braces", "花括号"));
        assert!(associated("bootstrap:clipboard", "写字板"));
        assert!(associated("bootstrap:clouds", "云层"));
        assert!(associated("bootstrap:cone", "圆锥体"));
        assert!(associated("bootstrap:dot", "圆点"));
        assert!(associated("bootstrap:funnel", "漏斗"));
        assert!(associated("bootstrap:heptagon", "七边形"));
        assert!(associated("bootstrap:pentagon", "五边形"));
        assert!(associated("bootstrap:hypnotize", "催眠"));
        assert!(associated("bootstrap:moisture", "湿气"));
        assert!(associated("bootstrap:postcard", "明信片"));
        assert!(associated("bootstrap:projector", "投影仪"));
        assert!(associated("bootstrap:scooter", "踏板车"));
        assert!(associated("bootstrap:smartwatch", "智能手表"));
        assert!(associated("bootstrap:speedometer", "速度计"));
        assert!(associated("bootstrap:tropical-storm", "热带风暴"));
        assert!(associated("bootstrap:thunderbolt", "雷击"));
        assert!(associated("font-awesome-solid:car-crash", "交通意外"));
        assert!(associated("font-awesome-solid:chess", "西洋棋"));
        assert!(associated("font-awesome-solid:children", "孩子们"));
        assert!(associated("font-awesome-solid:handcuffs", "手铐"));
        assert!(associated("font-awesome-solid:industry", "产业"));
        assert!(associated("font-awesome-solid:mosquito-net", "蚊帐"));
        assert!(associated("font-awesome-solid:ribbon", "丝带"));
        assert!(associated("font-awesome-solid:sleigh", "雪橇"));
        assert!(associated("font-awesome-solid:thumbtack", "大头钉"));
        assert!(associated("font-awesome-solid:timeline", "时间轴"));
        assert!(associated("heroicons-outline:archive-box", "档案盒"));
        assert!(associated("heroicons-outline:document", "文书"));
        assert!(associated("heroicons-outline:video-camera", "摄像机"));
        assert!(associated("lucide:album", "特辑"));
        assert!(associated("lucide:aperture", "光圈"));
        assert!(associated("lucide:component", "组件"));
        assert!(associated("lucide:lasso", "套索"));
        assert!(associated("lucide:line-chart", "线形图"));
        assert!(associated("lucide:milestone", "里程碑"));
        assert!(associated("lucide:paintbrush", "画刷"));
        assert!(associated("lucide:redo", "重做"));
        assert!(associated("lucide:sticker", "贴纸"));
        assert!(associated("lucide:sticky-note", "便利贴"));
        assert!(associated("lucide:vibrate", "振动"));
        assert!(associated("octicons:north-star-24", "北极星"));
        assert!(associated("octicons:ruby-24", "红宝石"));
        assert!(associated("octicons:squirrel-24", "松鼠"));
        assert!(associated("octicons:workflow-24", "工作流程"));
        assert!(associated("lucide:party-popper", "庆祝"));
        assert!(associated("lucide:file-spreadsheet", "电子表格"));
        assert!(associated("font-awesome-solid:microchip", "集成电路"));
        assert!(associated("bootstrap:window", "窗户"));
        assert!(associated("bootstrap:cloud-lightning-rain", "雷阵雨"));
        assert!(associated("font-awesome-solid:head-side-virus", "传染病"));
        assert!(associated("font-awesome-solid:plane-slash", "停航"));
        assert!(associated("font-awesome-solid:helicopter-symbol", "停机坪"));
        assert!(associated("font-awesome-solid:hill-avalanche", "雪崩"));
        assert!(associated("font-awesome-solid:hill-rockslide", "滑坡"));
        assert!(associated("font-awesome-solid:bowl-food", "饭碗"));
        assert!(associated("font-awesome-solid:panorama", "全景"));
        assert!(associated(
            "font-awesome-solid:person-arrow-up-from-line",
            "起立"
        ));
        assert!(associated(
            "font-awesome-solid:person-arrow-down-to-line",
            "蹲下"
        ));
        assert!(associated("font-awesome-solid:person-dress", "裙子"));
        assert!(associated("font-awesome-solid:dharmachakra", "法轮"));
        assert!(associated("font-awesome-solid:kaaba", "克尔白"));
        assert!(associated("font-awesome-solid:people-robbery", "抢劫"));
        assert!(associated("font-awesome-solid:equals", "等号"));
        assert!(associated("bootstrap:fuel-pump-diesel", "柴油"));
        assert!(associated("bootstrap:envelope-heart", "情书"));
        assert!(associated("bootstrap:envelope-paper", "信纸"));
        assert!(associated("bootstrap:bandaid", "创可贴"));
    }
    #[test]
    fn next_vendor_batch_associations_are_available() {
        assert!(associated("lucide:award", "嘉奖"));
        assert!(associated("lucide:book", "册子"));
        assert!(associated("lucide:building", "建筑物"));
        assert!(associated("lucide:contrast", "对比"));
        assert!(associated("lucide:currency", "货币"));
        assert!(associated("lucide:delete", "删除"));
        assert!(associated("lucide:edit", "编辑"));
        assert!(associated("lucide:expand", "扩大"));
        assert!(associated("lucide:files", "案卷"));
        assert!(associated("lucide:focus", "调焦"));
        assert!(associated("lucide:frown", "蹙眉"));
        assert!(associated("lucide:gauge", "量表"));
        assert!(associated("lucide:grid", "栅格"));
        assert!(associated("lucide:import", "传入"));
        assert!(associated("lucide:inspect", "检视"));
        assert!(associated("lucide:layout", "布局"));
        assert!(associated("lucide:pocket", "衣兜"));
        assert!(associated("lucide:share", "共享"));
        assert!(associated("lucide:shield", "盾牌"));
        assert!(associated("lucide:smartphone", "智能手机"));
        assert!(associated("lucide:snowflake", "雪片"));
        assert!(associated("lucide:speaker", "扬声器"));
        assert!(associated("lucide:sword", "佩剑"));
        assert!(associated("lucide:verified", "无误"));
        assert!(associated("font-awesome-solid:blog", "网络日记"));
        assert!(associated("font-awesome-solid:clone", "翻版"));
        assert!(associated("font-awesome-solid:compress", "压紧"));
        assert!(associated("font-awesome-solid:desktop", "台式电脑"));
        assert!(associated("font-awesome-solid:eject", "弹出"));
        assert!(associated("font-awesome-solid:flask", "长颈瓶"));
        assert!(associated("font-awesome-solid:message", "消息"));
        assert!(associated("font-awesome-solid:sort", "排序"));
        assert!(associated("font-awesome-solid:trash-can", "垃圾箱"));
        assert!(associated("bootstrap:broadcast", "播送"));
        assert!(associated("bootstrap:cash", "现款"));
        assert!(associated("bootstrap:dash", "破折号"));
        assert!(associated("bootstrap:houses", "民居"));
        assert!(associated("bootstrap:postage", "邮资"));
        assert!(associated("bootstrap:radioactive", "放射"));
        assert!(associated("bootstrap:stack", "堆叠"));
        assert!(associated("bootstrap:subtract", "减去"));
        assert!(associated("heroicons-mini-solid:paper-airplane", "纸飞机"));
        assert!(associated("heroicons-mini-solid:variable", "变元"));
        assert!(associated("octicons:code-of-conduct-16", "行为准则"));
        assert!(associated("octicons:law-16", "法律"));
        assert!(associated("octicons:note-16", "便签"));
        assert!(associated("octicons:pulse-16", "心搏"));
        assert!(associated("octicons:report-16", "报告"));
        assert!(associated("octicons:sign-in-16", "签到"));
    }
    #[test]
    fn second_vendor_batch_associations_are_available() {
        assert!(associated("lucide:cigarette-off", "戒烟"));
        assert!(associated("lucide:phone-outgoing", "拨号"));
        assert!(associated("lucide:voicemail", "语音信箱"));
        assert!(associated("lucide:scan-face", "人脸识别"));
        assert!(associated("lucide:wrap-text", "换行"));
        assert!(associated("lucide:server-crash", "崩溃"));
        assert!(associated("font-awesome-solid:bacterium", "杆菌"));
        assert!(associated("font-awesome-solid:whiskey-glass", "威士忌"));
        assert!(associated("font-awesome-solid:bottle-droplet", "滴瓶"));
        assert!(associated("font-awesome-solid:fan", "电扇"));
        assert!(associated("font-awesome-solid:hand-dots", "皮疹"));
        assert!(associated("font-awesome-solid:teeth-open", "张嘴"));
        assert!(associated("font-awesome-solid:mask-ventilator", "呼吸机"));
        assert!(associated("font-awesome-solid:user-injured", "伤员"));
        assert!(associated("font-awesome-solid:chess-rook", "城堡"));
        assert!(associated("font-awesome-solid:dice-d-20", "二十面体"));
        assert!(associated("font-awesome-solid:building-un", "联合国"));
        assert!(associated("font-awesome-solid:house-chimney-crack", "危房"));
        assert!(associated("font-awesome-solid:plane-arrival", "着陆"));
        assert!(associated("bootstrap:train-freight-front", "货运列车"));
        assert!(associated("bootstrap:minecart", "矿车"));
        assert!(associated("bootstrap:sign-do-not-enter", "禁止驶入"));
        assert!(associated("bootstrap:person-workspace", "工作站"));
        assert!(associated("bootstrap:person-vcard", "名片"));
        assert!(associated("bootstrap:incognito", "匿名"));
        assert!(associated("font-awesome-solid:transgender", "跨性别"));
        assert!(associated("font-awesome-solid:lari-sign", "拉里"));
        assert!(associated(
            "font-awesome-solid:brazilian-real-sign",
            "雷亚尔"
        ));
        assert!(associated("font-awesome-solid:rupiah-sign", "印尼盾"));
        assert!(associated("font-awesome-solid:litecoin-sign", "莱特币"));
        assert!(associated(
            "font-awesome-solid:circle-dollar-to-slot",
            "投币"
        ));
        assert!(associated("font-awesome-solid:shop-slash", "歇业"));
        assert!(associated("font-awesome-solid:rectangle-ad", "广告牌"));
        assert!(associated("font-awesome-solid:comments-dollar", "议价"));
        assert!(associated("font-awesome-solid:user-graduate", "毕业典礼"));
        assert!(associated("font-awesome-solid:file-prescription", "药方"));
        assert!(associated("font-awesome-solid:user-ninja", "忍者"));
        assert!(associated("font-awesome-solid:people-pulling", "拔河"));
        assert!(associated("font-awesome-solid:handshake-angle", "援助"));
        assert!(associated("font-awesome-solid:face-angry", "怒容"));
    }
    #[test]
    fn third_vendor_batch_associations_are_available() {
        assert!(associated("font-awesome-solid:chess-pawn", "兵卒"));
        assert!(associated("font-awesome-solid:eye-low-vision", "弱视"));
        assert!(associated("font-awesome-solid:skull-crossbones", "剧毒"));
        assert!(associated("font-awesome-solid:code-compare", "比较"));
        assert!(associated("lucide:regex", "正则表达式"));
        assert!(associated("font-awesome-solid:sack-xmark", "破产"));
        assert!(associated("font-awesome-solid:cent-sign", "美分"));
        assert!(associated(
            "font-awesome-solid:face-grin-tongue-wink",
            "做鬼脸"
        ));
        assert!(associated("lucide:sun-snow", "融雪"));
        assert!(associated("font-awesome-solid:cloud-showers-water", "洪涝"));
        assert!(associated(
            "font-awesome-solid:scale-unbalanced-flip",
            "失衡"
        ));
        assert!(associated("lucide:file-terminal", "脚本"));
        assert!(associated("lucide:folder-lock", "加密"));
        assert!(associated("lucide:list-music", "播放列表"));
        assert!(associated("lucide:timer-reset", "重置"));
        assert!(associated("lucide:archive-restore", "还原"));
        assert!(associated("lucide:file-key", "密钥"));
        assert!(associated("lucide:unlink", "断开"));
        assert!(associated("lucide:external-link", "外部链接"));
        assert!(associated("lucide:layout-dashboard", "仪表板"));
        assert!(associated("lucide:layout-template", "模板"));
        assert!(associated("lucide:sidebar", "侧边栏"));
        assert!(associated("lucide:calendar-clock", "预约"));
        assert!(associated("lucide:bell-ring", "响铃"));
        assert!(associated("lucide:cloud-off", "离线"));
        assert!(associated("lucide:cast", "投屏"));
    }
    #[test]
    fn fourth_vendor_batch_associations_are_available() {
        assert!(associated("lucide:dices", "掷骰子"));
        assert!(associated("font-awesome-solid:hand-back-fist", "握拳"));
        assert!(associated("octicons:mention-16", "提及"));
        assert!(associated("octicons:quote-16", "引述"));
        assert!(associated("lucide:server-off", "停机"));
        assert!(associated("octicons:fold-16", "折叠"));
        assert!(associated("lucide:equal-not", "不等号"));
        assert!(associated("lucide:sun-moon", "昼夜"));
        assert!(associated(
            "font-awesome-solid:tachograph-digital",
            "行车记录仪"
        ));
        assert!(associated("font-awesome-solid:kip-sign", "基普"));
        assert!(associated("font-awesome-solid:arrow-trend-up", "涨势"));
        assert!(associated("octicons:verified-16", "属实"));
        assert!(associated("octicons:organization-16", "团体"));
        assert!(associated(
            "font-awesome-solid:handshake-simple-slash",
            "决裂"
        ));
    }

    #[test]
    fn numeral_readings_use_cardinal_senses() {
        let words = all_words();
        for (hanzi, pinyin) in [("一", "yī"), ("三", "sān"), ("六", "liù"), ("九", "jiǔ")] {
            let numeral = words.iter().find(|word| word.hanzi == hanzi).unwrap();
            assert_eq!(numeral.pinyin, pinyin);
            assert_eq!(numeral.kind, AssociationKind::Direct);
        }
    }

    #[test]
    fn everyday_polyphonic_words_keep_the_intended_readings() {
        let words = all_words();
        for (hanzi, reading) in [
            ("女人", "nǚ rén"),
            ("女", "nǚ"),
            ("驴", "lǘ"),
            ("乐", "lè"),
            ("否", "fǒu"),
            ("说", "shuō"),
        ] {
            let word = words.iter().find(|word| word.hanzi == hanzi).unwrap();
            assert_eq!(word.pinyin, reading);
        }
    }
}
