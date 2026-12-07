use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use super::{AssociationKind, CatalogueStats, IconWord, domains};

pub fn all_words() -> Vec<IconWord> {
    static WORDS: OnceLock<Vec<IconWord>> = OnceLock::new();
    WORDS
        .get_or_init(|| {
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
    fn general_mapping_pass_32_associations_are_available() {
        assert!(associated("octicons:comment-discussion-16", "讨论"));
        assert!(associated("octicons:code-review-16", "审查"));
        assert!(associated("octicons:container-16", "集装箱"));
        assert!(associated("octicons:desktop-download-24", "下载"));
        assert!(associated("octicons:file-symlink-file-24", "快捷方式"));
        assert!(associated("octicons:paper-airplane-16", "纸飞机"));
        assert!(associated("octicons:package-dependencies-16", "依赖"));
        assert!(associated("octicons:report-24", "举报"));
        assert!(associated("octicons:tasklist-24", "任务"));
        assert!(associated("octicons:typography-16", "排版"));
        assert!(associated("heroicons-outline:cursor-arrow-ripple", "点击"));
        assert!(associated("heroicons-outline:bell-alert", "警报"));
        assert!(associated("heroicons-outline:variable", "变量"));
        assert!(associated("heroicons-outline:queue-list", "队列"));
        assert!(associated("heroicons-outline:globe-alt", "地球"));
        assert!(associated("lucide:file-badge", "证书"));
        assert!(associated("lucide:file-cog", "配置"));
        assert!(associated("lucide:cloud-cog", "云计算"));
        assert!(associated("lucide:folder-output", "导出"));
        assert!(associated("lucide:layout-list", "清单"));
        assert!(associated("lucide:signal-medium", "信号"));
        assert!(associated("lucide:plug-2", "插头"));
        assert!(associated("lucide:tv-2", "电视机"));
        assert!(associated("lucide:mic-2", "话筒"));
        assert!(associated("font-awesome-solid:bolt", "闪电"));
        assert!(associated("font-awesome-solid:signs-post", "路标"));
        assert!(associated("font-awesome-solid:users-rectangle", "会议"));
        assert!(associated("font-awesome-solid:square-virus", "病毒"));
        assert!(associated("font-awesome-solid:calendar-days", "日历"));
        assert!(associated("font-awesome-solid:border-all", "网格"));
        assert!(stats().icons >= 2136);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_31_associations_are_available() {
        assert!(associated("bootstrap:basket-3", "篮筐"));
        assert!(associated("bootstrap:flower-1", "花朵"));
        assert!(associated("bootstrap:cup", "杯子"));
        assert!(associated("bootstrap:chat-heart", "爱慕"));
        assert!(associated("bootstrap:chat-quote", "引语"));
        assert!(associated("bootstrap:chat-dots", "交谈"));
        assert!(associated("bootstrap:clock", "时钟"));
        assert!(associated("bootstrap:cloud-fog-2", "雾"));
        assert!(associated("bootstrap:coin", "硬币"));
        assert!(associated("bootstrap:fire", "火焰"));
        assert!(associated("bootstrap:hand-index", "食指"));
        assert!(associated("bootstrap:hearts", "爱情"));
        assert!(associated("bootstrap:images", "图片"));
        assert!(associated("bootstrap:inboxes", "收件箱"));
        assert!(associated("bootstrap:journals", "笔记本"));
        assert!(associated("bootstrap:person-video-2", "视频会议"));
        assert!(associated("bootstrap:recycle", "回收"));
        assert!(associated("bootstrap:robot", "机器人"));
        assert!(associated("bootstrap:rulers", "尺子"));
        assert!(associated("bootstrap:sticky", "便签"));
        assert!(associated("bootstrap:wallet-2", "钱包"));
        assert!(associated("font-awesome-solid:face-grin-squint", "大笑"));
        assert!(associated("font-awesome-solid:face-grin-beam", "笑容"));
        assert!(associated(
            "font-awesome-solid:square-poll-vertical",
            "民调"
        ));
        assert!(associated("font-awesome-solid:wand-sparkles", "魔杖"));
        assert!(associated("heroicons-outline:cursor-arrow-rays", "点击"));
        assert!(associated("heroicons-outline:user-circle", "头像"));
        assert!(associated("octicons:telescope-fill-24", "望远镜"));
        assert!(associated("octicons:megaphone-24", "扩音器"));
        assert!(associated("octicons:workflow-16", "流程"));
        assert!(stats().icons >= 2106);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_30_associations_are_available() {
        assert!(associated("lucide:alarm-check", "定时"));
        assert!(associated("lucide:calendar-plus", "日程"));
        assert!(associated("lucide:chevrons-left-right", "展开"));
        assert!(associated("lucide:chevrons-right-left", "收拢"));
        assert!(associated("lucide:code-2", "源代码"));
        assert!(associated("lucide:file-bar-chart", "报表"));
        assert!(associated("lucide:file-check", "审核"));
        assert!(associated("lucide:file-edit", "修订"));
        assert!(associated("lucide:file-key-2", "密钥"));
        assert!(associated("lucide:file-volume-2", "音频"));
        assert!(associated("lucide:folder-down", "下载"));
        assert!(associated("lucide:folder-up", "上传"));
        assert!(associated("lucide:layout-grid", "网格"));
        assert!(associated("lucide:mail-check", "送达"));
        assert!(associated("lucide:mouse-pointer-2", "光标"));
        assert!(associated("lucide:pause-circle", "暂停"));
        assert!(associated("lucide:rss", "订阅"));
        assert!(associated("lucide:separator-vertical", "分隔"));
        assert!(associated("lucide:signal-high", "信号"));
        assert!(associated("lucide:terminal-square", "终端"));
        assert!(associated("font-awesome-solid:arrows-to-circle", "汇聚"));
        assert!(associated("font-awesome-solid:arrow-up-9-1", "降序"));
        assert!(associated("font-awesome-solid:arrow-up-a-z", "升序"));
        assert!(associated("font-awesome-solid:child-dress", "女童"));
        assert!(associated("font-awesome-solid:comment-dollar", "报价"));
        assert!(associated("font-awesome-solid:file-lines", "文档"));
        assert!(associated(
            "font-awesome-solid:square-poll-horizontal",
            "民意调查"
        ));
        assert!(associated("font-awesome-solid:vial-circle-check", "化验"));
        assert!(stats().icons >= 2076);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_29_associations_are_available() {
        assert!(associated("lucide:align-center-horizontal", "居中"));
        assert!(associated("lucide:align-horizontal-space-between", "间隔"));
        assert!(associated(
            "lucide:align-vertical-distribute-center",
            "分布"
        ));
        assert!(associated("lucide:bookmark-plus", "收藏"));
        assert!(associated("lucide:calendar-check", "预约"));
        assert!(associated("lucide:calendar-x", "取消"));
        assert!(associated("lucide:clipboard-x", "作废"));
        assert!(associated("lucide:file-input", "输入"));
        assert!(associated("lucide:file-type", "字体"));
        assert!(associated("lucide:folder-closed", "文件夹"));
        assert!(associated("lucide:git-branch-plus", "分支"));
        assert!(associated("lucide:list-plus", "添加"));
        assert!(associated("lucide:locate", "定位"));
        assert!(associated("lucide:move-3-d", "三维"));
        assert!(associated("lucide:move-diagonal", "对角线"));
        assert!(associated("lucide:package-check", "验收"));
        assert!(associated("lucide:scaling", "缩放"));
        assert!(associated("lucide:separator-horizontal", "分隔"));
        assert!(associated("lucide:user-check", "核实"));
        assert!(associated("font-awesome-solid:star-of-life", "急救"));
        assert!(associated("font-awesome-solid:trash-can-arrow-up", "回收"));
        assert!(associated("font-awesome-solid:window-maximize", "最大化"));
        assert!(associated("bootstrap:badge-hd", "高清"));
        assert!(associated("bootstrap:badge-3-d", "立体"));
        assert!(associated("bootstrap:blockquote-left", "引语"));
        assert!(associated("bootstrap:displayport", "接口"));
        assert!(associated("bootstrap:file-earmark-binary", "二进制"));
        assert!(associated("bootstrap:file-earmark-lock", "加密"));
        assert!(associated("bootstrap:file-earmark-zip", "压缩"));
        assert!(associated("bootstrap:folder-symlink", "链接"));
        assert!(associated("bootstrap:person-heart", "爱心"));
        assert!(associated("bootstrap:shield-lock", "防护"));
        assert!(stats().icons >= 2048);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_28_associations_are_available() {
        assert!(associated("lucide:alarm-plus", "定时"));
        assert!(associated("lucide:bluetooth-connected", "连接"));
        assert!(associated("lucide:boxes", "方块"));
        assert!(associated("lucide:file-output", "导出"));
        assert!(associated("lucide:folder-input", "导入"));
        assert!(stats().icons >= 2016);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_27_associations_are_available() {
        assert!(associated("lucide:indent", "缩进"));
        assert!(associated("lucide:file-diff", "差异"));
        assert!(associated("lucide:file-json-2", "代码"));
        assert!(associated("lucide:folder-heart", "收藏夹"));
        assert!(associated("lucide:alert-octagon", "警告"));
        assert!(associated("lucide:bar-chart-horizontal", "条形图"));
        assert!(associated("lucide:circle-slashed", "禁止"));
        assert!(associated("lucide:move-horizontal", "水平"));
        assert!(associated("lucide:move-vertical", "垂直"));
        assert!(associated("lucide:volume", "扬声器"));
        assert!(associated("bootstrap:clipboard-pulse", "脉搏"));
        assert!(associated("bootstrap:cloud-moon", "多云"));
        assert!(associated("bootstrap:heart-arrow", "一见钟情"));
        assert!(associated("bootstrap:graph-down-arrow", "下跌"));
        assert!(associated("bootstrap:calendar-month", "月份"));
        assert!(associated("bootstrap:cursor-text", "光标"));
        assert!(associated("bootstrap:emoji-laughing", "大笑"));
        assert!(associated("bootstrap:emoji-frown", "愁眉苦脸"));
        assert!(associated("bootstrap:emoji-angry", "愤怒"));
        assert!(associated("bootstrap:text-center", "居中"));
        assert!(associated("bootstrap:spellcheck", "拼写"));
        assert!(associated(
            "font-awesome-solid:arrows-down-to-people",
            "集合"
        ));
        assert!(associated("font-awesome-solid:arrow-right-to-city", "进城"));
        assert!(associated(
            "font-awesome-solid:face-grin-tongue-squint",
            "吐舌头"
        ));
        assert!(associated("font-awesome-solid:face-grin-wide", "咧嘴"));
        assert!(associated(
            "font-awesome-solid:magnifying-glass-location",
            "查找"
        ));
        assert!(associated("font-awesome-solid:arrow-up-right-dots", "增长"));
        assert!(associated("font-awesome-solid:arrows-to-dot", "集中"));
        assert!(stats().icons >= 2011);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_26_associations_are_available() {
        assert!(associated("lucide:log-in", "登入"));
        assert!(associated("lucide:rotate-3-d", "旋转"));
        assert!(associated("lucide:flip-vertical", "翻转"));
        assert!(associated("lucide:shrink", "收缩"));
        assert!(associated("lucide:clipboard-type", "剪贴板"));
        assert!(associated("lucide:download-cloud", "下载"));
        assert!(associated("lucide:upload-cloud", "上传"));
        assert!(associated("lucide:file-volume", "音频"));
        assert!(associated("lucide:list-checks", "清单"));
        assert!(associated("lucide:phone-call", "通话"));
        assert!(associated("lucide:locate-fixed", "定位"));
        assert!(associated("lucide:file-down", "下载"));
        assert!(associated("lucide:file-up", "上传"));
        assert!(associated("bootstrap:database-lock", "锁定"));
        assert!(associated("bootstrap:plugin", "插件"));
        assert!(associated("bootstrap:fullscreen", "全屏"));
        assert!(associated("bootstrap:quote", "引用"));
        assert!(associated("bootstrap:peace", "和平"));
        assert!(associated("bootstrap:eject", "弹出"));
        assert!(associated("bootstrap:rewind", "倒带"));
        assert!(associated("bootstrap:fast-forward", "快进"));
        assert!(associated("bootstrap:regex", "正则表达式"));
        assert!(associated("bootstrap:snow-3", "雪花"));
        assert!(associated("font-awesome-solid:virus-covid", "冠状病毒"));
        assert!(associated(
            "font-awesome-solid:arrow-right-arrow-left",
            "互换"
        ));
        assert!(associated("font-awesome-solid:lock-open", "解锁"));
        assert!(associated("font-awesome-solid:trash-arrow-up", "恢复"));
        assert!(associated("font-awesome-solid:bullseye", "靶心"));
        assert!(stats().icons >= 1983);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_25_associations_are_available() {
        assert!(associated("lucide:cloud-moon-rain", "雨夜"));
        assert!(associated("lucide:folder-symlink", "快捷方式"));
        assert!(associated("lucide:heart-off", "失恋"));
        assert!(associated("lucide:sort-asc", "升序"));
        assert!(associated("lucide:sort-desc", "降序"));
        assert!(associated("font-awesome-solid:delete-left", "退格键"));
        assert!(associated("font-awesome-solid:diamond-turn-right", "右转"));
        assert!(associated("font-awesome-solid:bolt-lightning", "闪电"));
        assert!(associated("font-awesome-solid:face-laugh-wink", "眨眼"));
        assert!(associated("bootstrap:badge-cc", "字幕"));
        assert!(associated("bootstrap:badge-vr", "虚拟现实"));
        assert!(associated("bootstrap:badge-wc", "厕所"));
        assert!(associated("bootstrap:file-binary", "二进制"));
        assert!(associated("bootstrap:file-font", "字体"));
        assert!(associated("bootstrap:file-medical", "病历"));
        assert!(associated("bootstrap:file-music", "音频文件"));
        assert!(associated("bootstrap:file-spreadsheet", "电子表格"));
        assert!(associated("bootstrap:journal-richtext", "笔记"));
        assert!(stats().icons >= 1955);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_24_associations_are_available() {
        assert!(associated("lucide:repeat-1", "循环"));
        assert!(associated("lucide:text-cursor", "光标"));
        assert!(associated("lucide:tags", "标签"));
        assert!(associated("lucide:user-plus", "添加"));
        assert!(associated("font-awesome-solid:laptop-medical", "医疗"));
        assert!(associated("font-awesome-solid:crop-simple", "裁剪"));
        assert!(associated("font-awesome-solid:gauge-high", "高速"));
        assert!(associated("font-awesome-solid:users-gear", "管理"));
        assert!(associated("bootstrap:sign-merge-right", "汇合"));
        assert!(associated("bootstrap:usb-micro", "接口"));
        assert!(associated("bootstrap:clipboard-2-pulse", "体检"));
        assert!(associated("bootstrap:journal-bookmark", "笔记本"));
        assert!(associated("bootstrap:text-wrap", "换行"));
        assert!(associated("octicons:telescope-16", "望远镜"));
        assert!(associated("octicons:archive-24", "归档"));
        assert!(associated("octicons:key-asterisk-16", "密码"));
        assert!(stats().icons >= 1937);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_23_associations_are_available() {
        assert!(associated("lucide:calendar-days", "日历"));
        assert!(associated("lucide:calendar-heart", "纪念日"));
        assert!(associated("lucide:clipboard-edit", "记录"));
        assert!(associated("lucide:file-lock-2", "机密"));
        assert!(associated("lucide:list-video", "播放列表"));
        assert!(associated("lucide:mails", "邮件"));
        assert!(associated("lucide:plug-zap", "电源"));
        assert!(associated("lucide:package-search", "查验"));
        assert!(associated("font-awesome-solid:boxes-packing", "打包"));
        assert!(associated("font-awesome-solid:chart-bar", "条形图"));
        assert!(associated("font-awesome-solid:clock-rotate-left", "历史"));
        assert!(associated("font-awesome-solid:crosshairs", "瞄准"));
        assert!(associated("font-awesome-solid:mars-and-venus", "性别"));
        assert!(associated("font-awesome-solid:arrow-trend-down", "下降"));
        assert!(associated("font-awesome-solid:building-flag", "政府"));
        assert!(associated("bootstrap:airplane-engines", "客机"));
        assert!(associated("bootstrap:bank-2", "银行"));
        assert!(associated("bootstrap:bezier-2", "曲线"));
        assert!(associated("bootstrap:broadcast-pin", "广播"));
        assert!(associated("bootstrap:calendar-2-month", "月份"));
        assert!(associated("octicons:cloud-offline-24", "离线"));
        assert!(associated("octicons:comment-discussion-24", "讨论"));
        assert!(associated("octicons:device-camera-video-24", "摄像机"));
        assert!(associated("octicons:file-binary-16", "二进制"));
        assert!(associated("octicons:list-ordered-24", "序号"));
        assert!(associated("octicons:paper-airplane-24", "纸飞机"));
        assert!(stats().icons >= 1921);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_22_associations_are_available() {
        assert!(associated("lucide:file-json", "代码"));
        assert!(associated("lucide:file-pie-chart", "饼图"));
        assert!(associated("lucide:file-line-chart", "折线图"));
        assert!(associated("lucide:mail-search", "查找"));
        assert!(associated("lucide:mouse-pointer-click", "点击"));
        assert!(associated("lucide:text-cursor-input", "输入"));
        assert!(associated("font-awesome-solid:circle-radiation", "辐射"));
        assert!(associated(
            "font-awesome-solid:face-grin-squint-tears",
            "笑"
        ));
        assert!(associated("font-awesome-solid:face-kiss-beam", "亲吻"));
        assert!(associated("font-awesome-solid:file-csv", "表格"));
        assert!(associated("font-awesome-solid:file-pdf", "文档"));
        assert!(associated("font-awesome-solid:folder-tree", "目录"));
        assert!(associated("font-awesome-solid:house-chimney-user", "居家"));
        assert!(associated("font-awesome-solid:hand-spock", "手势"));
        assert!(associated("font-awesome-solid:mobile-button", "手机"));
        assert!(associated("font-awesome-solid:money-bill-1-wave", "纸币"));
        assert!(associated(
            "font-awesome-solid:people-arrows-left-right",
            "距离"
        ));
        assert!(associated("font-awesome-solid:rectangle-list", "清单"));
        assert!(associated("octicons:device-camera-16", "照相机"));
        assert!(associated("octicons:light-bulb-24", "灯泡"));
        assert!(associated("octicons:code-review-24", "审查"));
        assert!(associated("octicons:device-desktop-24", "显示器"));
        assert!(associated("octicons:container-24", "集装箱"));
        assert!(associated("octicons:flame-24", "火焰"));
        assert!(associated("octicons:ruby-16", "宝石"));
        assert!(associated("octicons:id-badge-16", "证件"));
        assert!(stats().icons >= 1895);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_21_associations_are_available() {
        assert!(associated("heroicons-outline:arrow-trending-up", "上涨"));
        assert!(associated("heroicons-outline:arrow-trending-down", "下跌"));
        assert!(associated("heroicons-outline:arrows-pointing-in", "缩小"));
        assert!(associated("heroicons-outline:arrows-pointing-out", "扩大"));
        assert!(associated("heroicons-outline:backward", "快退"));
        assert!(associated("heroicons-outline:forward", "快进"));
        assert!(associated(
            "heroicons-outline:chat-bubble-left-right",
            "对话"
        ));
        assert!(associated(
            "heroicons-outline:chat-bubble-left-ellipsis",
            "聊天"
        ));
        assert!(associated(
            "heroicons-outline:clipboard-document-check",
            "核对"
        ));
        assert!(associated("heroicons-outline:document-text", "文档"));
        assert!(associated(
            "heroicons-outline:magnifying-glass-minus",
            "缩小"
        ));
        assert!(associated(
            "heroicons-outline:magnifying-glass-plus",
            "放大"
        ));
        assert!(associated("heroicons-outline:pencil-square", "编辑"));
        assert!(associated("heroicons-outline:shield-check", "安全"));
        assert!(associated("heroicons-outline:shield-exclamation", "警戒"));
        assert!(associated("heroicons-outline:square-3-stack-3-d", "图层"));
        assert!(associated("font-awesome-solid:user-gear", "管理员"));
        assert!(associated("font-awesome-solid:arrow-down-a-z", "排序"));
        assert!(associated("font-awesome-solid:arrow-down-z-a", "降序"));
        assert!(associated("font-awesome-solid:hand", "手掌"));
        assert!(stats().icons >= 1869);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_20_associations_are_available() {
        assert!(associated(
            "heroicons-outline:archive-box-arrow-down",
            "归档"
        ));
        assert!(associated("heroicons-outline:book-open", "书本"));
        assert!(associated("heroicons-outline:building-office-2", "办公楼"));
        assert!(associated("heroicons-outline:calendar-days", "日历"));
        assert!(associated("heroicons-outline:chart-bar", "柱状图"));
        assert!(associated("heroicons-outline:chart-pie", "饼图"));
        assert!(associated(
            "heroicons-outline:clipboard-document-list",
            "清单"
        ));
        assert!(associated("heroicons-outline:cloud-arrow-down", "下载"));
        assert!(associated("heroicons-outline:cloud-arrow-up", "上传"));
        assert!(associated("heroicons-outline:credit-card", "信用卡"));
        assert!(associated(
            "heroicons-outline:document-magnifying-glass",
            "查阅"
        ));
        assert!(associated("heroicons-outline:envelope", "信封"));
        assert!(associated("heroicons-outline:eye-slash", "隐藏"));
        assert!(associated("heroicons-outline:fire", "火焰"));
        assert!(associated("heroicons-outline:language", "翻译"));
        assert!(associated("heroicons-outline:map", "地图"));
        assert!(associated("heroicons-outline:megaphone", "扩音器"));
        assert!(associated("heroicons-outline:microphone", "麦克风"));
        assert!(associated("heroicons-outline:musical-note", "音符"));
        assert!(associated("heroicons-outline:paper-airplane", "纸飞机"));
        assert!(associated(
            "heroicons-outline:phone-arrow-down-left",
            "来电"
        ));
        assert!(associated("heroicons-outline:photo", "照片"));
        assert!(associated("heroicons-outline:scissors", "剪刀"));
        assert!(associated("heroicons-outline:server-stack", "服务器"));
        assert!(associated("heroicons-outline:signal-slash", "失联"));
        assert!(associated("heroicons-outline:speaker-wave", "扬声器"));
        assert!(associated("heroicons-outline:table-cells", "表格"));
        assert!(associated("heroicons-outline:trash", "垃圾桶"));
        assert!(stats().icons >= 1849);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_19_associations_are_available() {
        assert!(associated("heroicons-solid:building-storefront", "店铺"));
        assert!(associated("heroicons-solid:banknotes", "纸币"));
        assert!(associated("heroicons-solid:briefcase", "公文包"));
        assert!(associated("heroicons-solid:eye-dropper", "滴管"));
        assert!(associated("heroicons-solid:funnel", "漏斗"));
        assert!(associated("heroicons-solid:lifebuoy", "救生圈"));
        assert!(associated("heroicons-solid:megaphone", "扩音器"));
        assert!(associated("heroicons-solid:paint-brush", "画笔"));
        assert!(associated("heroicons-solid:paper-clip", "回形针"));
        assert!(associated("heroicons-solid:radio", "收音机"));
        assert!(associated("heroicons-solid:scale", "天平"));
        assert!(associated("heroicons-solid:wrench-screwdriver", "工具"));
        assert!(associated("heroicons-solid:shopping-bag", "购物袋"));
        assert!(associated("heroicons-solid:home-modern", "住宅"));
        assert!(associated(
            "heroicons-solid:presentation-chart-line",
            "折线图"
        ));
        assert!(associated("heroicons-solid:chart-pie", "饼图"));
        assert!(associated("heroicons-solid:tag", "标签"));
        assert!(associated("heroicons-solid:hand-raised", "举手"));
        assert!(associated("heroicons-solid:musical-note", "音符"));
        assert!(associated("heroicons-solid:rocket-launch", "发射"));
        assert!(associated("octicons:plug-24", "插头"));
        assert!(associated("octicons:stopwatch-16", "秒表"));
        assert!(associated("feather:voicemail", "语音信箱"));
        assert!(associated("feather:aperture", "光圈"));
        assert!(associated("feather:cloud-drizzle", "毛毛雨"));
        assert!(associated("feather:cloud-lightning", "雷雨"));
        assert!(stats().icons >= 1821);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_18_associations_are_available() {
        assert!(associated("bootstrap:bicycle", "自行车"));
        assert!(associated("bootstrap:buildings", "建筑群"));
        assert!(associated("bootstrap:journal-album", "相册"));
        assert!(associated("bootstrap:hand-thumbs-up", "赞成"));
        assert!(associated("bootstrap:hand-thumbs-down", "反对"));
        assert!(associated("bootstrap:signpost-2", "路标"));
        assert!(associated("bootstrap:hourglass-split", "沙漏"));
        assert!(associated("bootstrap:arrow-through-heart-fill", "爱情"));
        assert!(associated("bootstrap:stickies", "便签"));
        assert!(associated("bootstrap:telephone-forward", "转接"));
        assert!(associated("bootstrap:type-bold", "粗体"));
        assert!(associated("bootstrap:type-italic", "斜体"));
        assert!(associated("bootstrap:type-underline", "下划线"));
        assert!(associated("bootstrap:p-circle", "停车场"));
        assert!(associated("font-awesome-solid:file-waveform", "波形"));
        assert!(associated("font-awesome-solid:cloud-arrow-down", "下载"));
        assert!(associated("font-awesome-solid:cloud-arrow-up", "上传"));
        assert!(associated("heroicons-outline:gift", "礼物"));
        assert!(associated("heroicons-outline:cube", "立方体"));
        assert!(associated("heroicons-outline:identification", "身份证"));
        assert!(associated("heroicons-outline:printer", "打印机"));
        assert!(associated("heroicons-outline:truck", "卡车"));
        assert!(associated("heroicons-outline:trophy", "奖杯"));
        assert!(associated("heroicons-outline:light-bulb", "灯泡"));
        assert!(associated("heroicons-outline:lock-open", "开锁"));
        assert!(associated("heroicons-outline:envelope-open", "信封"));
        assert!(associated("heroicons-outline:receipt-percent", "折扣"));
        assert!(associated("heroicons-outline:face-frown", "不悦"));
        assert!(stats().icons >= 1795);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_17_associations_are_available() {
        assert!(associated("bootstrap:device-hdd", "硬盘"));
        assert!(associated("bootstrap:life-preserver", "救生圈"));
        assert!(associated("bootstrap:globe-europe-africa", "地球"));
        assert!(associated("bootstrap:sign-stop", "停车"));
        assert!(associated("bootstrap:eyeglasses", "眼镜"));
        assert!(associated("bootstrap:capsule", "胶囊"));
        assert!(associated("bootstrap:ticket-detailed", "票券"));
        assert!(associated("bootstrap:piggy-bank", "存钱罐"));
        assert!(associated("bootstrap:rocket-takeoff", "发射"));
        assert!(associated("bootstrap:snow", "雪花"));
        assert!(associated("bootstrap:wind", "风"));
        assert!(associated("bootstrap:water", "水波"));
        assert!(associated("bootstrap:heartbreak", "心碎"));
        assert!(associated("bootstrap:emoji-kiss", "亲吻"));
        assert!(associated("bootstrap:emoji-heart-eyes", "爱慕"));
        assert!(associated("lucide:clipboard", "写字板"));
        assert!(associated("lucide:file-audio-2", "音频"));
        assert!(associated("lucide:file-video-2", "视频"));
        assert!(stats().icons >= 1767);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_16_associations_are_available() {
        assert!(associated("font-awesome-solid:bell-slash", "静音"));
        assert!(associated("font-awesome-solid:book-bookmark", "书签"));
        assert!(associated("font-awesome-solid:box-archive", "档案盒"));
        assert!(associated("font-awesome-solid:calendar-week", "星期"));
        assert!(associated("font-awesome-solid:calendar-day", "日期"));
        assert!(associated("font-awesome-solid:cloud-sun", "多云"));
        assert!(associated("font-awesome-solid:computer", "电脑"));
        assert!(associated("font-awesome-solid:copy", "复制"));
        assert!(associated("font-awesome-solid:dice", "骰子"));
        assert!(associated("font-awesome-solid:eye-slash", "隐藏"));
        assert!(associated("font-awesome-solid:face-smile-wink", "眨眼"));
        assert!(associated("font-awesome-solid:fire-flame-curved", "火焰"));
        assert!(associated("font-awesome-solid:hand-point-left", "左边"));
        assert!(associated("font-awesome-solid:hand-point-right", "右边"));
        assert!(associated("font-awesome-solid:images", "图片"));
        assert!(associated("font-awesome-solid:link-slash", "断开"));
        assert!(associated("font-awesome-solid:list-check", "清单"));
        assert!(associated("font-awesome-solid:map-location-dot", "地图"));
        assert!(associated("font-awesome-solid:plane-up", "飞机"));
        assert!(associated("font-awesome-solid:ruler-vertical", "直尺"));
        assert!(associated("font-awesome-solid:shield-heart", "保护"));
        assert!(associated("font-awesome-solid:tarp-droplet", "防水"));
        assert!(associated("font-awesome-solid:tags", "标签"));
        assert!(associated("font-awesome-solid:temperature-empty", "低温"));
        assert!(associated("font-awesome-solid:temperature-full", "高温"));
        assert!(associated("font-awesome-solid:tree", "树"));
        assert!(associated("font-awesome-solid:wine-glass-empty", "酒杯"));
        assert!(associated("lucide:file-symlink", "快捷方式"));
        assert!(associated("lucide:folder-search-2", "查找"));
        assert!(stats().icons >= 1749);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_15_associations_are_available() {
        assert!(associated("lucide:file-warning", "警告"));
        assert!(associated("lucide:folders", "文件夹"));
        assert!(associated("lucide:italic", "斜体"));
        assert!(associated("lucide:bold", "粗体"));
        assert!(associated("lucide:lasso-select", "套索"));
        assert!(associated("lucide:mouse-pointer", "光标"));
        assert!(associated("lucide:volume-x", "静音"));
        assert!(associated("font-awesome-solid:martini-glass", "鸡尾酒"));
        assert!(associated("font-awesome-solid:microphone-lines", "话筒"));
        assert!(associated("font-awesome-solid:list-ol", "编号"));
        assert!(associated("font-awesome-solid:table-columns", "栏"));
        assert!(associated("font-awesome-solid:table-cells", "表格"));
        assert!(associated("font-awesome-solid:sliders", "滑块"));
        assert!(associated("font-awesome-solid:unlock-keyhole", "解锁"));
        assert!(associated("font-awesome-solid:power-off", "电源"));
        assert!(associated(
            "font-awesome-solid:magnifying-glass-plus",
            "放大"
        ));
        assert!(associated(
            "font-awesome-solid:magnifying-glass-minus",
            "缩小"
        ));
        assert!(associated("font-awesome-solid:quote-right", "引号"));
        assert!(associated("font-awesome-solid:shapes", "几何图形"));
        assert!(associated("font-awesome-solid:poop", "粪便"));
        assert!(associated("font-awesome-solid:universal-access", "无障碍"));
        assert!(associated("font-awesome-solid:ticket-simple", "票券"));
        assert!(associated("font-awesome-solid:hand-holding", "托举"));
        assert!(stats().icons >= 1720);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_14_associations_are_available() {
        assert!(associated("bootstrap:box-seam", "纸箱"));
        assert!(associated("bootstrap:camera-reels", "摄影机"));
        assert!(associated("bootstrap:capsule-pill", "胶囊"));
        assert!(associated("bootstrap:hdmi", "接口"));
        assert!(associated("bootstrap:credit-card-2-front", "信用卡"));
        assert!(associated("bootstrap:flower-3", "花朵"));
        assert!(associated("bootstrap:house-door", "住宅"));
        assert!(associated("bootstrap:usb-symbol", "通用串行总线"));
        assert!(associated("bootstrap:stoplights", "交通灯"));
        assert!(associated("bootstrap:graph-down", "下降"));
        assert!(associated("bootstrap:graph-up", "上升"));
        assert!(associated("bootstrap:envelope-paper-heart", "情书"));
        assert!(associated("heroicons-outline:building-library", "图书馆"));
        assert!(associated("heroicons-outline:home-modern", "住宅"));
        assert!(associated("heroicons-outline:receipt-refund", "退款"));
        assert!(associated("heroicons-outline:document-duplicate", "副本"));
        assert!(associated("heroicons-outline:cube-transparent", "立方体"));
        assert!(associated(
            "heroicons-outline:presentation-chart-bar",
            "演示"
        ));
        assert!(associated("heroicons-outline:speaker-x-mark", "静音"));
        assert!(associated("heroicons-outline:command-line", "命令行"));
        assert!(associated("heroicons-outline:bug-ant", "蚂蚁"));
        assert!(associated("octicons:beaker-24", "锥形瓶"));
        assert!(associated("octicons:file-zip-24", "压缩包"));
        assert!(associated("octicons:file-binary-24", "二进制"));
        assert!(associated("octicons:file-media-24", "多媒体"));
        assert!(associated("octicons:paintbrush-16", "画笔"));
        assert!(associated("octicons:mortar-board-24", "毕业"));
        assert!(associated("octicons:stopwatch-24", "秒表"));
        assert!(associated("font-awesome-solid:chart-gantt", "进度表"));
        assert!(associated("font-awesome-solid:gifts", "礼品"));
        assert!(associated("font-awesome-solid:feather-pointed", "羽毛"));
        assert!(associated("font-awesome-solid:briefcase-medical", "急救箱"));
        assert!(associated("font-awesome-solid:tents", "帐篷"));
        assert!(associated("font-awesome-solid:house-signal", "无线网络"));
        assert!(stats().icons >= 1697);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_13_associations_are_available() {
        assert!(associated("font-awesome-solid:align-center", "居中"));
        assert!(associated("font-awesome-solid:arrow-down-1-9", "升序"));
        assert!(associated("font-awesome-solid:arrow-down-9-1", "降序"));
        assert!(associated("font-awesome-solid:battery-empty", "没电"));
        assert!(associated("font-awesome-solid:chart-column", "柱状图"));
        assert!(associated("font-awesome-solid:chart-pie", "饼图"));
        assert!(associated("font-awesome-solid:file-image", "图片"));
        assert!(associated("font-awesome-solid:file-video", "视频"));
        assert!(associated(
            "font-awesome-solid:microphone-lines-slash",
            "静音"
        ));
        assert!(associated("font-awesome-solid:photo-film", "多媒体"));
        assert!(associated("font-awesome-solid:thumbs-down", "反对"));
        assert!(associated("font-awesome-solid:thumbs-up", "赞同"));
        assert!(associated("font-awesome-solid:virus-covid-slash", "防疫"));
        assert!(associated("font-awesome-solid:wand-magic-sparkles", "魔法"));
        assert!(associated("lucide:clipboard-check", "核对"));
        assert!(associated("lucide:file-scan", "扫描"));
        assert!(associated("lucide:folder-search", "查找"));
        assert!(associated("lucide:link-2-off", "断开"));
        assert!(associated("lucide:switch-camera", "切换"));
        assert!(associated("lucide:music-4", "音符"));
        assert!(stats().icons >= 1663);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_12_associations_are_available() {
        assert!(associated("font-awesome-solid:handshake-simple", "握手"));
        assert!(associated("font-awesome-solid:car-rear", "汽车"));
        assert!(associated("font-awesome-solid:money-bill-wave", "钞票"));
        assert!(associated("font-awesome-solid:ruler-horizontal", "直尺"));
        assert!(associated("font-awesome-solid:martini-glass-empty", "酒杯"));
        assert!(associated("font-awesome-solid:tornado", "龙卷风"));
        assert!(associated("bootstrap:cloud-rain-heavy", "暴雨"));
        assert!(associated("bootstrap:cloud-drizzle", "毛毛雨"));
        assert!(associated("bootstrap:cloud-hail", "冰雹"));
        assert!(associated("bootstrap:cloud-lightning-rain-fill", "雷雨"));
        assert!(associated("bootstrap:cup-hot-fill", "热饮"));
        assert!(associated("bootstrap:cash-stack", "现金"));
        assert!(associated("bootstrap:hdd-rack", "服务器"));
        assert!(associated("bootstrap:train-freight-front-fill", "货车"));
        assert!(associated("bootstrap:taxi-front-fill", "出租车"));
        assert!(associated("bootstrap:fuel-pump-diesel-fill", "柴油"));
        assert!(associated("bootstrap:sign-turn-slight-left", "左转"));
        assert!(associated("bootstrap:sign-turn-slight-right", "右转"));
        assert!(associated("bootstrap:safe-2-fill", "保险柜"));
        assert!(associated("bootstrap:postcard-fill", "明信片"));
        assert!(associated("bootstrap:balloon-heart", "气球"));
        assert!(associated("lucide:pen-tool", "钢笔"));
        assert!(associated("lucide:phone-forwarded", "转接"));
        assert!(associated("lucide:file-lock", "加密"));
        assert!(stats().icons >= 1643);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_11_associations_are_available() {
        assert!(associated("heroicons-outline:beaker", "烧瓶"));
        assert!(associated("heroicons-outline:building-storefront", "店铺"));
        assert!(associated("heroicons-outline:banknotes", "纸币"));
        assert!(associated("heroicons-outline:briefcase", "公文包"));
        assert!(associated("heroicons-outline:calculator", "计算器"));
        assert!(associated("heroicons-outline:camera", "照相机"));
        assert!(associated("heroicons-outline:circle-stack", "数据库"));
        assert!(associated("heroicons-outline:computer-desktop", "台式电脑"));
        assert!(associated("heroicons-outline:cpu-chip", "芯片"));
        assert!(associated("heroicons-outline:eye-dropper", "滴管"));
        assert!(associated("heroicons-outline:film", "胶片"));
        assert!(associated("heroicons-outline:gift-top", "礼品"));
        assert!(associated("heroicons-outline:hand-raised", "举手"));
        assert!(associated("heroicons-outline:hand-thumb-down", "反对"));
        assert!(associated("heroicons-outline:hand-thumb-up", "赞成"));
        assert!(associated("heroicons-outline:lifebuoy", "救生圈"));
        assert!(associated("heroicons-outline:newspaper", "报纸"));
        assert!(associated("heroicons-outline:paint-brush", "画笔"));
        assert!(associated("heroicons-outline:paper-clip", "回形针"));
        assert!(associated("heroicons-outline:puzzle-piece", "拼图"));
        assert!(associated("heroicons-outline:qr-code", "二维码"));
        assert!(associated("heroicons-outline:radio", "收音机"));
        assert!(associated("heroicons-outline:rocket-launch", "发射"));
        assert!(associated("heroicons-outline:wrench-screwdriver", "维修"));
        assert!(associated(
            "heroicons-outline:presentation-chart-line",
            "演示"
        ));
        assert!(associated("octicons:squirrel-16", "松鼠"));
        assert!(associated("octicons:telescope-24", "望远镜"));
        assert!(associated("octicons:hourglass-24", "沙漏"));
        assert!(associated("octicons:law-24", "天平"));
        assert!(associated("octicons:pulse-24", "脉搏"));
        assert!(associated("octicons:hubot-24", "机器人"));
        assert!(associated("lucide:gamepad-2", "游戏手柄"));
        assert!(associated("lucide:flower-2", "花朵"));
        assert!(associated("lucide:file-axis-3-d", "坐标系"));
        assert!(associated("lucide:asterisk", "星号"));
        assert!(associated("lucide:at-sign", "艾特"));
        assert!(associated("lucide:clipboard-signature", "签字"));
        assert!(associated("lucide:power-off", "关机"));
        assert!(stats().icons >= 1619);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_10_associations_are_available() {
        assert!(associated("lucide:battery-charging", "充电"));
        assert!(associated("lucide:file-archive", "压缩"));
        assert!(associated("lucide:file-image", "图片"));
        assert!(associated("lucide:file-code", "源代码"));
        assert!(associated("lucide:file-video", "视频"));
        assert!(associated("lucide:file-search", "检索"));
        assert!(associated("lucide:folder-tree", "目录"));
        assert!(associated("lucide:folder-archive", "归档"));
        assert!(associated("lucide:folder-key", "加密"));
        assert!(associated("lucide:screen-share", "共享"));
        assert!(associated("lucide:wand-2", "魔杖"));
        assert!(associated("font-awesome-solid:address-card", "名片"));
        assert!(associated("font-awesome-solid:apple-whole", "苹果"));
        assert!(associated("font-awesome-solid:bag-shopping", "购物袋"));
        assert!(associated("font-awesome-solid:beer-mug-empty", "啤酒"));
        assert!(associated("font-awesome-solid:bell-concierge", "服务"));
        assert!(associated("font-awesome-solid:bugs", "害虫"));
        assert!(associated("font-awesome-solid:bus-simple", "公共汽车"));
        assert!(associated("font-awesome-solid:cubes", "积木"));
        assert!(associated("font-awesome-solid:drumstick-bite", "鸡腿"));
        assert!(associated("font-awesome-solid:envelope-open", "信封"));
        assert!(associated(
            "font-awesome-solid:glass-water-droplet",
            "饮用水"
        ));
        assert!(associated("font-awesome-solid:hand-point-down", "向下"));
        assert!(associated(
            "font-awesome-solid:house-chimney-window",
            "住宅"
        ));
        assert!(associated("bootstrap:fuel-pump", "加油站"));
        assert!(associated("bootstrap:inbox", "收件箱"));
        assert!(associated("bootstrap:journal-code", "代码"));
        assert!(associated("bootstrap:music-note-beamed", "音符"));
        assert!(associated("bootstrap:person-rolodex", "通讯录"));
        assert!(associated("bootstrap:prescription-2", "药瓶"));
        assert!(associated("bootstrap:stars", "闪耀"));
        assert!(associated("bootstrap:ticket-perforated", "票券"));
        assert!(associated("bootstrap:train-lightrail-front", "轻轨"));
        assert!(associated("bootstrap:universal-access", "无障碍"));
        assert!(associated("bootstrap:virus-2", "病毒"));
        assert!(associated("bootstrap:window-stack", "窗口"));
        assert!(associated("font-awesome-solid:oil-can", "机油"));
        assert!(associated("font-awesome-solid:object-group", "组合"));
        assert!(associated("font-awesome-solid:venus-mars", "两性"));
        assert!(stats().icons >= 1581);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_09_associations_are_available() {
        assert!(associated("font-awesome-solid:cloud-sun-rain", "太阳雨"));
        assert!(associated("font-awesome-solid:hat-cowboy-side", "牛仔"));
        assert!(associated("font-awesome-solid:cake-candles", "生日"));
        assert!(associated("font-awesome-solid:dolly", "手推车"));
        assert!(associated("font-awesome-solid:flask-vial", "实验"));
        assert!(associated("font-awesome-solid:hands-holding", "捧"));
        assert!(associated("font-awesome-solid:hand-holding-hand", "援助"));
        assert!(associated(
            "font-awesome-solid:house-chimney-medical",
            "诊所"
        ));
        assert!(associated(
            "font-awesome-solid:house-flood-water-circle-arrow-right",
            "水灾"
        ));
        assert!(associated("font-awesome-solid:house-user", "居家"));
        assert!(associated("font-awesome-solid:language", "翻译"));
        assert!(associated("font-awesome-solid:laptop-file", "电子文件"));
        assert!(associated(
            "font-awesome-solid:magnifying-glass-chart",
            "分析"
        ));
        assert!(associated(
            "font-awesome-solid:magnifying-glass-dollar",
            "估价"
        ));
        assert!(associated("font-awesome-solid:money-check-dollar", "支票"));
        assert!(associated("font-awesome-solid:paste", "粘贴"));
        assert!(associated(
            "font-awesome-solid:person-skiing-nordic",
            "滑雪"
        ));
        assert!(associated("font-awesome-solid:phone-volume", "通话"));
        assert!(associated("font-awesome-solid:podcast", "播客"));
        assert!(associated("font-awesome-solid:record-vinyl", "唱片"));
        assert!(associated("font-awesome-solid:road-circle-xmark", "封路"));
        assert!(associated("font-awesome-solid:shop-lock", "停业"));
        assert!(associated("font-awesome-solid:tower-broadcast", "广播"));
        assert!(associated("bootstrap:cup-hot", "热饮"));
        assert!(associated("bootstrap:cup-straw", "吸管"));
        assert!(associated("bootstrap:easel-2", "画架"));
        assert!(associated("bootstrap:pc-display-horizontal", "台式机"));
        assert!(associated("bootstrap:phone-vibrate", "振动"));
        assert!(associated("bootstrap:postcard-heart", "贺卡"));
        assert!(associated("bootstrap:receipt-cutoff", "收据"));
        assert!(associated("bootstrap:safe-2", "保险柜"));
        assert!(associated("bootstrap:sign-railroad", "铁路"));
        assert!(associated("bootstrap:usb-plug", "插头"));
        assert!(associated("bootstrap:voicemail", "语音信箱"));
        assert!(associated("bootstrap:webcam", "摄像头"));
        assert!(associated("bootstrap:window-split", "分屏"));
        assert!(stats().icons >= 1542);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_08_associations_are_available() {
        assert!(associated("font-awesome-solid:clover", "四叶草"));
        assert!(associated("font-awesome-solid:dumpster", "垃圾箱"));
        assert!(associated("font-awesome-solid:sign-hanging", "招牌"));
        assert!(associated("font-awesome-solid:tree-city", "绿化"));
        assert!(associated("font-awesome-solid:van-shuttle", "小巴"));
        assert!(associated("font-awesome-solid:wheelchair-move", "轮椅"));
        assert!(associated("bootstrap:sign-stop-lights", "红绿灯"));
        assert!(associated("bootstrap:sign-intersection-y-fill", "岔路"));
        assert!(associated("bootstrap:globe-americas", "美洲"));
        assert!(associated("bootstrap:qr-code-scan", "扫码"));
        assert!(associated("bootstrap:yin-yang", "阴阳"));
        assert!(associated("lucide:file-signature", "签名"));
        assert!(associated("lucide:package-open", "开箱"));
        assert!(associated("lucide:phone-incoming", "来电"));
        assert!(associated("lucide:curly-braces", "花括号"));
        assert!(associated("lucide:subscript", "下标"));
        assert!(associated("lucide:superscript", "上标"));
        assert!(associated("lucide:underline", "下划线"));
        assert!(associated("lucide:wifi-off", "断网"));
        assert!(associated("font-awesome-solid:address-book", "通讯录"));
        assert!(associated("font-awesome-solid:baseball-bat-ball", "棒球"));
        assert!(associated("font-awesome-solid:camera-retro", "照相机"));
        assert!(associated("font-awesome-solid:campground", "营地"));
        assert!(associated("font-awesome-solid:clipboard-user", "档案"));
        assert!(associated("font-awesome-solid:file-medical", "病历"));
        assert!(associated("font-awesome-solid:folder-open", "文件夹"));
        assert!(associated("font-awesome-solid:hand-peace", "胜利"));
        assert!(associated("font-awesome-solid:hand-sparkles", "洗手"));
        assert!(associated("font-awesome-solid:person-biking", "骑车"));
        assert!(associated("font-awesome-solid:road-spikes", "路障"));
        assert!(associated("bootstrap:journal-medical", "病历"));
        assert!(associated("bootstrap:pin-angle", "图钉"));
        assert!(associated("bootstrap:house-lock", "锁门"));
        assert!(associated("bootstrap:watch", "手表"));
        assert!(associated("bootstrap:thermometer-snow", "低温"));
        assert!(associated("bootstrap:thermometer-sun", "高温"));
        assert!(associated("bootstrap:taxi-front", "出租车"));
        assert!(associated("bootstrap:moon-stars", "夜晚"));
        assert!(associated("bootstrap:house-heart", "家庭"));
        assert!(associated("bootstrap:usb-drive-fill", "优盘"));
        assert!(stats().icons >= 1506);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_07_associations_are_available() {
        assert!(associated("bootstrap:bucket", "水桶"));
        assert!(associated("bootstrap:briefcase", "公文包"));
        assert!(associated("bootstrap:brush", "画笔"));
        assert!(associated("bootstrap:bug", "昆虫"));
        assert!(associated("bootstrap:building", "建筑物"));
        assert!(associated("bootstrap:calculator", "计算器"));
        assert!(associated("bootstrap:camera", "相机"));
        assert!(associated("bootstrap:compass", "指南针"));
        assert!(associated("bootstrap:door-open", "房门"));
        assert!(associated("bootstrap:ear", "耳朵"));
        assert!(associated("bootstrap:egg-fried", "荷包蛋"));
        assert!(associated("bootstrap:eraser", "橡皮擦"));
        assert!(associated("bootstrap:fan", "风扇"));
        assert!(associated("bootstrap:film", "胶片"));
        assert!(associated("bootstrap:flag", "旗帜"));
        assert!(associated("bootstrap:gem", "宝石"));
        assert!(associated("bootstrap:hammer", "锤子"));
        assert!(associated("bootstrap:headset", "耳麦"));
        assert!(associated("bootstrap:heart-pulse", "心跳"));
        assert!(associated("bootstrap:hospital", "医院"));
        assert!(associated("bootstrap:key", "钥匙"));
        assert!(associated("bootstrap:keyboard", "键盘"));
        assert!(associated("bootstrap:laptop", "笔记本电脑"));
        assert!(associated("bootstrap:lightbulb", "灯泡"));
        assert!(associated("bootstrap:lungs", "肺"));
        assert!(associated("bootstrap:map", "地图"));
        assert!(associated("bootstrap:megaphone", "扩音器"));
        assert!(associated("bootstrap:memory", "内存"));
        assert!(associated("bootstrap:mic", "麦克风"));
        assert!(associated("bootstrap:mouse", "鼠标"));
        assert!(associated("bootstrap:newspaper", "报纸"));
        assert!(associated("bootstrap:palette", "调色板"));
        assert!(associated("bootstrap:pencil", "铅笔"));
        assert!(associated("bootstrap:pin", "图钉"));
        assert!(associated("bootstrap:plug", "插头"));
        assert!(associated("bootstrap:printer", "打印机"));
        assert!(associated("bootstrap:receipt", "收据"));
        assert!(associated("bootstrap:rocket", "火箭"));
        assert!(associated("bootstrap:scissors", "剪刀"));
        assert!(associated("bootstrap:screwdriver", "螺丝刀"));
        assert!(associated("bootstrap:shop", "店铺"));
        assert!(associated("bootstrap:speaker", "扬声器"));
        assert!(associated("bootstrap:stopwatch", "秒表"));
        assert!(associated("bootstrap:trophy", "奖杯"));
        assert!(associated("bootstrap:truck", "卡车"));
        assert!(associated("heroicons-outline:cake", "蛋糕"));
        assert!(associated("heroicons-outline:funnel", "漏斗"));
        assert!(associated("heroicons-outline:home", "房子"));
        assert!(associated("heroicons-outline:scale", "天平"));
        assert!(associated("heroicons-outline:shopping-bag", "袋子"));
        assert!(associated("heroicons-outline:shopping-cart", "购物车"));
        assert!(associated("heroicons-outline:wallet", "钱包"));
        assert!(associated("heroicons-outline:wrench", "扳手"));
        assert!(associated("lucide:feather", "羽毛"));
        assert!(associated("lucide:gavel", "法槌"));
        assert!(associated("lucide:ghost", "幽灵"));
        assert!(associated("lucide:inbox", "收件箱"));
        assert!(associated("lucide:lightbulb", "灯泡"));
        assert!(associated("lucide:paint-bucket", "油漆"));
        assert!(associated("lucide:stethoscope", "听诊器"));
        assert!(associated("font-awesome-solid:anchor", "锚"));
        assert!(associated("font-awesome-solid:bicycle", "自行车"));
        assert!(associated("font-awesome-solid:bullhorn", "扩音器"));
        assert!(associated("font-awesome-solid:chair", "椅子"));
        assert!(associated("font-awesome-solid:computer-mouse", "鼠标"));
        assert!(associated("font-awesome-solid:droplet", "水滴"));
        assert!(associated("font-awesome-solid:envelope", "信封"));
        assert!(associated("font-awesome-solid:fingerprint", "指纹"));
        assert!(associated("font-awesome-solid:house", "房子"));
        assert!(associated("font-awesome-solid:microphone", "麦克风"));
        assert!(associated("font-awesome-solid:mug-saucer", "咖啡"));
        assert!(associated("font-awesome-solid:robot", "机器人"));
        assert!(associated("font-awesome-solid:snowflake", "雪花"));
        assert!(associated("font-awesome-solid:utensils", "刀叉"));
        assert!(associated("font-awesome-solid:plug", "插头"));
        assert!(associated("font-awesome-solid:cart-shopping", "购物车"));
        assert!(associated("font-awesome-solid:basket-shopping", "篮子"));
        assert!(associated("font-awesome-solid:music", "音乐"));
        assert!(associated("font-awesome-solid:lock", "挂锁"));
        assert!(associated("font-awesome-solid:gear", "齿轮"));
        assert!(associated("font-awesome-solid:store", "店铺"));
        assert!(associated("font-awesome-solid:trash", "垃圾桶"));
        assert!(associated("font-awesome-solid:mobile", "手机"));
        assert!(associated("bootstrap:eyedropper", "滴管"));
        assert!(associated("bootstrap:ev-station", "充电站"));
        assert!(associated("bootstrap:postage-heart", "邮票"));
        assert!(associated("bootstrap:credit-card-2-back", "磁条"));
        assert!(associated("font-awesome-solid:eye-dropper", "滴管"));
        assert!(associated("font-awesome-solid:heart-crack", "心碎"));
        assert!(associated("font-awesome-solid:person-digging", "挖掘"));
        assert!(associated("lucide:lightbulb-off", "熄灯"));
        assert!(stats().icons >= 1466);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_06_associations_are_available() {
        assert!(associated("font-awesome-solid:baby", "婴儿"));
        assert!(associated("font-awesome-solid:bath", "浴缸"));
        assert!(associated("font-awesome-solid:bed", "床"));
        assert!(associated("font-awesome-solid:bell", "铃铛"));
        assert!(associated("font-awesome-solid:binoculars", "双筒望远镜"));
        assert!(associated("font-awesome-solid:bone", "骨头"));
        assert!(associated("font-awesome-solid:book", "册子"));
        assert!(associated("font-awesome-solid:book-open", "书"));
        assert!(associated("font-awesome-solid:box", "纸箱"));
        assert!(associated("font-awesome-solid:briefcase", "公文包"));
        assert!(associated("font-awesome-solid:brush", "画笔"));
        assert!(associated("font-awesome-solid:bug", "昆虫"));
        assert!(associated("font-awesome-solid:building", "建筑物"));
        assert!(associated("font-awesome-solid:bus", "公共汽车"));
        assert!(associated("font-awesome-solid:calculator", "计算器"));
        assert!(associated("font-awesome-solid:camera", "相机"));
        assert!(associated("font-awesome-solid:car", "汽车"));
        assert!(associated("font-awesome-solid:carrot", "胡萝卜"));
        assert!(associated("font-awesome-solid:clapperboard", "场记板"));
        assert!(associated("font-awesome-solid:clipboard-list", "清单"));
        assert!(associated("font-awesome-solid:cloud-rain", "雨"));
        assert!(associated("font-awesome-solid:coins", "硬币"));
        assert!(associated("font-awesome-solid:compass", "指南针"));
        assert!(associated("font-awesome-solid:cookie", "饼干"));
        assert!(associated("font-awesome-solid:credit-card", "信用卡"));
        assert!(associated("font-awesome-solid:crown", "王冠"));
        assert!(associated("font-awesome-solid:database", "数据库"));
        assert!(associated("font-awesome-solid:display", "台式机"));
        assert!(associated("font-awesome-solid:egg", "鸡蛋"));
        assert!(associated("font-awesome-solid:eraser", "橡皮擦"));
        assert!(associated("font-awesome-solid:eye", "眼睛"));
        assert!(associated("font-awesome-solid:film", "胶片"));
        assert!(associated("font-awesome-solid:gamepad", "游戏"));
        assert!(associated("font-awesome-solid:gift", "礼物"));
        assert!(associated("font-awesome-solid:glasses", "眼镜"));
        assert!(associated("font-awesome-solid:globe", "地球"));
        assert!(associated("font-awesome-solid:graduation-cap", "毕业"));
        assert!(associated("font-awesome-solid:hammer", "锤子"));
        assert!(associated("font-awesome-solid:hard-drive", "硬盘"));
        assert!(associated("font-awesome-solid:headphones", "耳机"));
        assert!(associated("font-awesome-solid:heart-pulse", "心跳"));
        assert!(associated("font-awesome-solid:highlighter", "荧光笔"));
        assert!(associated("font-awesome-solid:hourglass", "沙漏"));
        assert!(associated("font-awesome-solid:ice-cream", "冰淇淋"));
        assert!(associated("font-awesome-solid:key", "钥匙"));
        assert!(associated("font-awesome-solid:keyboard", "键盘"));
        assert!(associated("font-awesome-solid:laptop", "笔记本电脑"));
        assert!(associated("font-awesome-solid:leaf", "叶子"));
        assert!(associated("font-awesome-solid:magnet", "磁铁"));
        assert!(associated("font-awesome-solid:map", "地图"));
        assert!(associated("font-awesome-solid:medal", "奖牌"));
        assert!(associated("font-awesome-solid:microscope", "显微镜"));
        assert!(associated("font-awesome-solid:mountain", "山"));
        assert!(associated("font-awesome-solid:newspaper", "报纸"));
        assert!(associated("font-awesome-solid:paintbrush", "画刷"));
        assert!(associated("font-awesome-solid:pencil", "铅笔"));
        assert!(associated("font-awesome-solid:phone", "电话"));
        assert!(associated("font-awesome-solid:plane", "飞机"));
        assert!(associated("font-awesome-solid:radio", "收音机"));
        assert!(associated("font-awesome-solid:rainbow", "彩虹"));
        assert!(associated("font-awesome-solid:rocket", "火箭"));
        assert!(associated("font-awesome-solid:ruler", "尺子"));
        assert!(associated("font-awesome-solid:sailboat", "帆船"));
        assert!(associated("font-awesome-solid:scissors", "剪刀"));
        assert!(associated("font-awesome-solid:scroll", "卷轴"));
        assert!(associated("font-awesome-solid:shield", "盾牌"));
        assert!(associated("font-awesome-solid:shirt", "短袖"));
        assert!(associated("font-awesome-solid:skull", "头骨"));
        assert!(associated("font-awesome-solid:syringe", "注射器"));
        assert!(associated("font-awesome-solid:tablet", "平板电脑"));
        assert!(associated("font-awesome-solid:tent", "帐篷"));
        assert!(associated("font-awesome-solid:thermometer", "温度计"));
        assert!(associated("font-awesome-solid:ticket", "门票"));
        assert!(associated("font-awesome-solid:train", "火车"));
        assert!(associated("font-awesome-solid:trophy", "奖杯"));
        assert!(associated("font-awesome-solid:truck", "卡车"));
        assert!(associated("font-awesome-solid:tv", "电视机"));
        assert!(associated("font-awesome-solid:umbrella", "雨伞"));
        assert!(associated("font-awesome-solid:wallet", "钱包"));
        assert!(associated("font-awesome-solid:wrench", "扳手"));
        assert!(associated("lucide:clock-1", "一点"));
        assert!(associated("font-awesome-solid:window-minimize", "最小化"));
        assert!(associated("octicons:eye-closed-16", "闭眼"));
        assert!(associated("lucide:bomb", "炸弹"));
        assert!(associated("lucide:copyright", "版权"));
        assert!(associated("lucide:file-audio", "音频"));
        assert!(associated("lucide:git-branch", "分支"));
        assert!(associated("lucide:git-merge", "合并"));
        assert!(associated("lucide:git-fork", "分叉"));
        assert!(associated("lucide:smartphone-charging", "充电"));
        assert!(associated("lucide:bell-off", "静音"));
        assert!(associated("lucide:luggage", "行李箱"));
        assert!(associated("lucide:paperclip", "回形针"));
        assert!(associated("lucide:sheet", "电子表格"));
        assert!(associated("lucide:life-buoy", "救生圈"));
        assert!(associated("lucide:lamp-wall-down", "壁灯"));
        assert!(associated("lucide:lamp", "灯罩"));
        assert!(associated("lucide:gem", "宝石"));
        assert!(associated("lucide:grab", "握拳"));
        assert!(associated("lucide:hand-metal", "摇滚乐"));
        assert!(associated("lucide:palette", "调色板"));
        assert!(associated("lucide:sofa", "沙发"));
        assert!(associated("lucide:utensils-crossed", "刀叉"));
        assert!(associated("lucide:person-standing", "站立"));
        assert!(associated("lucide:cloudy", "阴云"));
        assert!(associated("lucide:droplets", "水珠"));
        assert!(associated("bootstrap:tornado", "龙卷风"));
        assert!(associated("bootstrap:tsunami", "海啸"));
        assert!(associated("bootstrap:hurricane", "飓风"));
        assert!(associated("bootstrap:minecart-loaded", "矿车"));
        assert!(associated("bootstrap:joystick", "操纵杆"));
        assert!(associated("bootstrap:headset-vr", "虚拟现实"));
        assert!(associated("bootstrap:modem-fill", "调制解调器"));
        assert!(associated("bootstrap:motherboard-fill", "主板"));
        assert!(associated("bootstrap:sd-card", "存储卡"));
        assert!(associated("bootstrap:sim", "电话卡"));
        assert!(associated("bootstrap:router-fill", "路由器"));
        assert!(associated("bootstrap:projector-fill", "投影仪"));
        assert!(associated("bootstrap:vinyl-fill", "唱片"));
        assert!(associated("bootstrap:mailbox-2", "信箱"));
        assert!(associated("bootstrap:sign-yield", "让路"));
        assert!(associated("bootstrap:sign-dead-end-fill", "死胡同"));
        assert!(associated("font-awesome-solid:chess-board", "棋盘"));
        assert!(associated("font-awesome-solid:bridge-water", "桥梁"));
        assert!(associated("font-awesome-solid:hands-praying", "祈祷"));
        assert!(associated("font-awesome-solid:hands-bubbles", "洗手"));
        assert!(associated("font-awesome-solid:helmet-safety", "安全帽"));
        assert!(associated("font-awesome-solid:head-side-mask", "口罩"));
        assert!(associated("font-awesome-solid:id-badge", "胸牌"));
        assert!(associated("font-awesome-solid:id-card-clip", "证件"));
        assert!(associated("font-awesome-solid:jet-fighter-up", "战斗机"));
        assert!(associated("font-awesome-solid:layer-group", "图层"));
        assert!(associated("font-awesome-solid:lemon", "柠檬"));
        assert!(associated(
            "font-awesome-solid:martini-glass-citrus",
            "鸡尾酒"
        ));
        assert!(associated("font-awesome-solid:mars", "男性"));
        assert!(associated("font-awesome-solid:venus", "女性"));
        assert!(associated("font-awesome-solid:mobile-retro", "手机"));
        assert!(associated("font-awesome-solid:money-bills", "钞票"));
        assert!(associated("font-awesome-solid:network-wired", "局域网"));
        assert!(associated("font-awesome-solid:note-sticky", "便签"));
        assert!(associated("font-awesome-solid:not-equal", "不等号"));
        assert!(associated("font-awesome-solid:paper-plane", "纸飞机"));
        assert!(associated("font-awesome-solid:pen-clip", "圆珠笔"));
        assert!(associated("font-awesome-solid:pizza-slice", "比萨饼"));
        assert!(associated("font-awesome-solid:plane-departure", "起飞"));
        assert!(associated("font-awesome-solid:plant-wilt", "枯萎"));
        assert!(associated("font-awesome-solid:poo", "粪便"));
        assert!(associated("font-awesome-solid:print", "打印"));
        assert!(associated("font-awesome-solid:puzzle-piece", "拼图"));
        assert!(associated("font-awesome-solid:qrcode", "二维码"));
        assert!(associated("font-awesome-solid:scale-balanced", "天平"));
        assert!(associated("font-awesome-solid:shower", "淋浴"));
        assert!(associated("font-awesome-solid:smoking", "吸烟"));
        assert!(associated("font-awesome-solid:suitcase-medical", "急救箱"));
        assert!(associated("font-awesome-solid:tablets", "药片"));
        assert!(associated("font-awesome-solid:teeth", "牙齿"));
        assert!(associated("font-awesome-solid:toilet-portable", "公厕"));
        assert!(associated("font-awesome-solid:wine-glass", "酒杯"));
        assert!(stats().icons >= 1375);
        assert_eq!(stats().registered_icons, 8970);
    }

    #[test]
    fn general_mapping_pass_05_associations_are_available() {
        assert!(associated("font-awesome-solid:brain", "脑"));
        assert!(associated("font-awesome-solid:brain", "脑子"));
        assert!(associated("font-awesome-solid:hand-pointer", "指向"));
        assert!(associated("font-awesome-solid:less-than-equal", "至多"));
        assert!(associated("font-awesome-solid:hat-wizard", "巫师"));
        assert!(associated("font-awesome-solid:screwdriver", "螺丝起子"));
        assert!(associated("font-awesome-solid:fish-fins", "鳍"));
        assert!(associated(
            "font-awesome-solid:table-tennis-paddle-ball",
            "球拍"
        ));
        assert!(associated("font-awesome-solid:feather", "翎毛"));
        assert!(associated("font-awesome-solid:otter", "獭"));
        assert!(associated("font-awesome-solid:mosquito", "蚊虫"));
        assert!(associated("font-awesome-solid:spider", "蛛"));
        assert!(associated("lucide:sprout", "萌芽"));
        assert!(associated("lucide:shrub", "树丛"));
        assert!(associated("font-awesome-solid:wheat-awn", "麦子"));
        assert!(associated("lucide:citrus", "橘"));
        assert!(associated("font-awesome-solid:bread-slice", "吐司"));
        assert!(associated("lucide:chef-hat", "大厨"));
        assert!(associated("lucide:chef-hat", "下厨"));
        assert!(associated("lucide:cake", "糕点"));
        assert!(associated("font-awesome-solid:broom", "清扫"));
        assert!(associated("font-awesome-solid:mattress-pillow", "褥子"));
        assert!(associated("font-awesome-solid:faucet", "龙头"));
        assert!(associated("font-awesome-solid:toilet", "厕所"));
        assert!(associated("font-awesome-solid:toilet-paper", "手纸"));
        assert!(associated("lucide:lamp-ceiling", "顶灯"));
        assert!(associated("lucide:bed", "寝室"));
        assert!(associated("bootstrap:basket", "篮子"));
        assert!(associated("bootstrap:ladder", "梯"));
        assert!(associated("font-awesome-solid:mosquito-net", "帐子"));
        assert!(associated("lucide:box", "纸盒"));
        assert!(associated("lucide:axe", "斧子"));
        assert!(associated("font-awesome-solid:mortar-pestle", "研磨"));
        assert!(associated("lucide:magnet", "吸铁石"));
        assert!(associated("lucide:circle", "圆圈"));
        assert!(associated("font-awesome-solid:radiation", "辐射"));
        assert!(associated("font-awesome-solid:user-astronaut", "航天员"));
        assert!(associated("font-awesome-solid:user-astronaut", "太空人"));
        assert!(associated("font-awesome-solid:person-pregnant", "孕妇"));
        assert!(associated("font-awesome-solid:person-pregnant", "妊娠"));
        assert!(associated(
            "font-awesome-solid:person-breastfeeding",
            "喂奶"
        ));
        assert!(associated("font-awesome-solid:hand-fist", "拳"));
        assert!(associated("lucide:eye", "目"));
        assert!(associated("lucide:eye", "眼"));
        assert!(associated("font-awesome-solid:pills", "药物"));
        assert!(associated("font-awesome-solid:bandage", "包扎"));
        assert!(associated("font-awesome-solid:user-doctor", "医师"));
        assert!(associated("lucide:syringe", "接种"));
        assert!(associated("font-awesome-solid:helicopter", "直升飞机"));
        assert!(associated("font-awesome-solid:taxi", "的士"));
        assert!(associated("font-awesome-solid:train-subway", "地铁"));
        assert!(associated("font-awesome-solid:ferry", "渡轮"));
        assert!(associated("font-awesome-solid:ship", "船舶"));
        assert!(associated("lucide:car", "车辆"));
        assert!(associated("font-awesome-solid:traffic-light", "信号灯"));
        assert!(associated("font-awesome-solid:road", "马路"));
        assert!(associated("font-awesome-solid:car-burst", "撞车"));
        assert!(associated("font-awesome-solid:jet-fighter", "歼击机"));
        assert!(associated(
            "font-awesome-solid:person-walking-luggage",
            "旅行者"
        ));
        assert!(associated("lucide:laptop", "手提电脑"));
        assert!(associated("lucide:cpu", "中央处理器"));
        assert!(associated("lucide:monitor", "荧屏"));
        assert!(associated("lucide:hard-drive", "硬磁盘"));
        assert!(associated("lucide:bot", "机器人学"));
        assert!(associated("font-awesome-solid:barcode", "条码"));
        assert!(associated("bootstrap:gpu-card", "图形卡"));
        assert!(associated("bootstrap:motherboard", "母板"));
        assert!(associated("lucide:copy", "拷贝"));
        assert!(associated("lucide:search", "检索"));
        assert!(associated("font-awesome-solid:laptop-code", "程序员"));
        assert!(stats().words >= 2373);
        assert_eq!(stats().registered_icons, 8970);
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
        assert!(associated(
            "font-awesome-solid:head-side-cough-slash",
            "止咳"
        ));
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
