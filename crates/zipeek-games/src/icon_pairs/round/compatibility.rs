use super::super::catalogue::associated;
use super::Candidate;

pub fn similar_icons(a: &str, b: &str) -> bool {
    const GROUPS: &[&[&str]] = &[
        &[
            "font-awesome-solid:tty",
            "lucide:phone",
            "lucide:keyboard",
        ],
        &[
            "font-awesome-solid:vial-virus",
            "font-awesome-solid:virus",
            "font-awesome-solid:viruses",
            "font-awesome-solid:lungs-virus",
            "font-awesome-solid:head-side-virus",
            "lucide:flask-conical",
        ],
        &[
            "font-awesome-solid:bong",
            "lucide:flask-conical",
            "lucide:flask-round",
            "font-awesome-solid:flask",
        ],
        &[
            "font-awesome-solid:head-side-cough-slash",
            "font-awesome-solid:head-side-cough",
            "font-awesome-solid:head-side-virus",
            "font-awesome-solid:mask-face",
        ],
        &[
            "bootstrap:usb-c",
            "lucide:usb",
            "bootstrap:usb-drive",
        ],
        &[
            "lucide:monitor-speaker",
            "lucide:monitor",
            "lucide:speaker",
            "lucide:headphones",
            "lucide:radio",
        ],
        &[
            "octicons:mirror-24",
            "bootstrap:symmetry-horizontal",
        ],
        &[
            "heroicons-outline:building-office",
            "lucide:building",
            "lucide:building-2",
            "font-awesome-solid:building-user",
            "font-awesome-solid:building-ngo",
        ],
        &[
            "octicons:browser-24",
            "bootstrap:window",
            "bootstrap:shop-window",
        ],
        &[
            "bootstrap:border-outer",
            "lucide:square",
            "lucide:rectangle-horizontal",
        ],
        &[
            "lucide:arrow-left-right",
            "font-awesome-solid:arrows-left-right-to-line",
        ],
        &[
            "font-awesome-solid:file-signature",
            "font-awesome-solid:signature",
            "font-awesome-solid:file-contract",
        ],
        &[
            "font-awesome-solid:microphone-slash",
            "lucide:speaker",
        ],
        &[
            "lucide:clock",
            "lucide:watch",
            "lucide:alarm-clock",
        ],
        &[
            "font-awesome-solid:hot-tub-person",
            "lucide:bath",
            "lucide:shower-head",
        ],
        &[
            "font-awesome-solid:image-portrait",
            "font-awesome-solid:id-card",
            "bootstrap:person-vcard",
            "lucide:image",
            "lucide:camera",
        ],
        &[
            "font-awesome-solid:vials",
            "font-awesome-solid:vial",
            "lucide:pipette",
        ],
        &["lucide:rectangle-horizontal", "lucide:square"],
        &["font-awesome-solid:ship", "font-awesome-solid:ferry"],
        &["font-awesome-solid:mug-hot", "lucide:coffee"],
        &["lucide:glass-water", "font-awesome-solid:whiskey-glass"],
        &["font-awesome-solid:warehouse", "font-awesome-solid:building-wheat"],
        &["lucide:leaf", "lucide:tree-deciduous"],
        &[
            "font-awesome-solid:wheat-awn",
            "font-awesome-solid:plate-wheat",
            "font-awesome-solid:jar-wheat",
        ],
        &[
            "lucide:graduation-cap",
            "font-awesome-solid:user-graduate",
            "font-awesome-solid:school",
            "lucide:book-open",
        ],
        &[
            "lucide:book-open",
            "lucide:book",
            "font-awesome-solid:book-open-reader",
        ],
        &[
            "font-awesome-solid:user-nurse",
            "font-awesome-solid:user-doctor",
            "font-awesome-solid:hand-holding-medical",
        ],
        &[
            "lucide:code",
            "font-awesome-solid:file-code",
            "lucide:file-terminal",
        ],
        &["lucide:mountain", "lucide:mountain-snow"],
        &["font-awesome-solid:umbrella-beach", "lucide:umbrella"],
        &["font-awesome-solid:umbrella-beach", "font-awesome-solid:person-walking-luggage"],
        &["font-awesome-solid:umbrella-beach", "lucide:map"],
        &["lucide:shopping-bag", "bootstrap:handbag"],
        &[
            "font-awesome-solid:id-card",
            "bootstrap:person-vcard",
            "font-awesome-solid:passport",
        ],
        &["lucide:zap-off", "lucide:zap"],
        &["lucide:zap-off", "lucide:power"],
        &[
            "font-awesome-solid:phone-slash",
            "lucide:phone",
            "lucide:phone-outgoing",
        ],
        &[
            "lucide:lamp-desk",
            "lucide:lamp-ceiling",
            "lucide:lamp-floor",
            "lucide:lamp-wall-up",
            "font-awesome-solid:lightbulb",
        ],
        &[
            "lucide:arrow-up-left",
            "lucide:arrow-up-right",
            "lucide:arrow-down-right",
            "bootstrap:arrow-down-left",
        ],
        &[
            "lucide:baggage-claim",
            "font-awesome-solid:suitcase-rolling",
            "font-awesome-solid:suitcase",
            "lucide:backpack",
        ],
        &["lucide:cog", "lucide:settings", "font-awesome-solid:gears"],
        &[
            "font-awesome-solid:door-open",
            "font-awesome-solid:door-closed",
        ],
        &["lucide:angry", "lucide:annoyed"],
        &[
            "lucide:tree-pine",
            "lucide:tree-deciduous",
            "lucide:shrub",
            "lucide:trees",
        ],
        &[
            "lucide:cloud",
            "lucide:cloud-rain",
            "lucide:cloud-snow",
            "lucide:cloud-fog",
            "lucide:cloud-hail",
            "lucide:cloud-lightning",
        ],
        &[
            "lucide:folder",
            "lucide:folder-open",
            "lucide:archive",
            "lucide:file-box",
        ],
        &[
            "lucide:arrow-left-right",
            "lucide:shuffle",
            "lucide:arrow-up-down",
        ],
        &["lucide:sun", "lucide:sunrise", "lucide:sunset"],
        &[
            "lucide:rotate-cw",
            "lucide:rotate-ccw",
            "lucide:refresh-cw",
            "lucide:undo",
        ],
        &[
            "lucide:align-left",
            "lucide:align-center",
            "lucide:align-right",
            "lucide:list",
        ],
        &[
            "lucide:rewind",
            "lucide:fast-forward",
            "lucide:skip-forward",
            "lucide:play",
        ],
        &["lucide:lock", "lucide:unlock"],
        &["font-awesome-solid:horse", "font-awesome-solid:horse-head"],
        &["font-awesome-solid:fish", "font-awesome-solid:fish-fins"],
        &["font-awesome-solid:pills", "font-awesome-solid:capsules"],
        &[
            "font-awesome-solid:truck-medical",
            "font-awesome-solid:truck-moving",
            "font-awesome-solid:truck-fast",
            "font-awesome-solid:truck-pickup",
        ],
        &[
            "lucide:train",
            "font-awesome-solid:train-tram",
            "font-awesome-solid:train-subway",
        ],
        &["lucide:plane", "font-awesome-solid:jet-fighter"],
        &[
            "lucide:home",
            "font-awesome-solid:house-medical",
            "font-awesome-solid:house-flag",
        ],
        &[
            "font-awesome-solid:chess-king",
            "font-awesome-solid:chess-queen",
            "font-awesome-solid:chess-knight",
        ],
        &[
            "font-awesome-solid:face-grin-wink",
            "font-awesome-solid:face-kiss-wink-heart",
        ],
        &[
            "lipis-flag-icons-4-x-3:nl",
            "lipis-flag-icons-4-x-3:lu",
            "lipis-flag-icons-4-x-3:ru",
        ],
        &[
            "lipis-flag-icons-4-x-3:ie",
            "lipis-flag-icons-4-x-3:it",
            "lipis-flag-icons-4-x-3:mx",
        ],
        &["lipis-flag-icons-4-x-3:pl", "lipis-flag-icons-4-x-3:id"],
        &["lipis-flag-icons-4-x-3:at", "lipis-flag-icons-4-x-3:lv"],
        &[
            "lipis-flag-icons-4-x-3:sk",
            "lipis-flag-icons-4-x-3:si",
            "lipis-flag-icons-4-x-3:rs",
        ],
        &[
            "lipis-flag-icons-4-x-3:se",
            "lipis-flag-icons-4-x-3:fi",
            "lipis-flag-icons-4-x-3:no",
            "lipis-flag-icons-4-x-3:dk",
            "lipis-flag-icons-4-x-3:is",
        ],
        &["lucide:bed", "font-awesome-solid:mattress-pillow"],
        &["lucide:music", "lucide:music-2"],
        &[
            "lucide:scale",
            "font-awesome-solid:weight-scale",
            "font-awesome-solid:weight-hanging",
        ],
        &[
            "lucide:book-open",
            "font-awesome-solid:book-atlas",
            "font-awesome-solid:book-bible",
            "font-awesome-solid:book-quran",
            "font-awesome-solid:book-open-reader",
        ],
        &["lipis-flag-icons-4-x-3:au", "lipis-flag-icons-4-x-3:nz"],
        &["lipis-flag-icons-4-x-3:sg", "lipis-flag-icons-4-x-3:id"],
        &[
            "font-awesome-solid:face-grin-stars",
            "font-awesome-solid:face-grin-wink",
            "lucide:laugh",
        ],
        &[
            "font-awesome-solid:face-sad-tear",
            "font-awesome-solid:face-tired",
            "lucide:meh",
        ],
        &[
            "font-awesome-solid:face-grimace",
            "font-awesome-solid:face-dizzy",
        ],
        &[
            "font-awesome-solid:face-flushed",
            "font-awesome-solid:face-surprise",
        ],
        &[
            "lucide:lamp-desk",
            "lucide:lamp-ceiling",
            "lucide:lamp-floor",
            "lucide:lamp-wall-up",
            "font-awesome-solid:lightbulb",
            "bootstrap:lightbulb-off",
        ],
        &[
            "lucide:shopping-bag",
            "lucide:shopping-cart",
            "bootstrap:basket",
            "bootstrap:handbag",
        ],
        &[
            "lucide:cloud",
            "lucide:cloud-rain",
            "lucide:cloud-snow",
            "lucide:cloud-fog",
            "lucide:cloud-hail",
            "lucide:cloud-lightning",
            "lucide:cloud-sun",
            "lucide:cloud-moon",
            "lucide:cloud-drizzle",
            "lucide:cloud-rain-wind",
            "lucide:cloud-sun-rain",
            "bootstrap:cloud-sleet",
            "font-awesome-solid:cloud-showers-heavy",
        ],
        &[
            "lucide:thermometer",
            "lucide:thermometer-sun",
            "lucide:thermometer-snowflake",
            "font-awesome-solid:temperature-arrow-up",
            "font-awesome-solid:temperature-arrow-down",
        ],
        &[
            "lucide:home",
            "font-awesome-solid:house-medical",
            "font-awesome-solid:house-flag",
            "font-awesome-solid:house-fire",
            "font-awesome-solid:house-flood-water",
            "font-awesome-solid:house-crack",
            "font-awesome-solid:house-lock",
            "font-awesome-solid:house-tsunami",
        ],
        &[
            "lucide:car",
            "font-awesome-solid:car-side",
            "font-awesome-solid:taxi",
        ],
        &[
            "font-awesome-solid:truck-medical",
            "font-awesome-solid:truck-moving",
            "font-awesome-solid:truck-fast",
            "font-awesome-solid:truck-pickup",
            "font-awesome-solid:truck-droplet",
            "font-awesome-solid:truck-plane",
            "font-awesome-solid:truck-front",
            "lucide:truck",
        ],
        &[
            "font-awesome-solid:road",
            "font-awesome-solid:road-bridge",
            "font-awesome-solid:road-circle-exclamation",
            "font-awesome-solid:road-circle-check",
            "font-awesome-solid:road-lock",
        ],
        &[
            "bootstrap:signpost-split",
            "bootstrap:sign-turn-right",
            "bootstrap:sign-turn-left",
            "bootstrap:sign-dead-end",
            "bootstrap:sign-intersection",
            "bootstrap:sign-intersection-y",
        ],
        &[
            "lucide:globe",
            "font-awesome-solid:earth-africa",
            "font-awesome-solid:earth-americas",
            "font-awesome-solid:earth-asia",
            "font-awesome-solid:earth-europe",
            "font-awesome-solid:earth-oceania",
        ],
        &[
            "font-awesome-solid:prescription-bottle",
            "font-awesome-solid:prescription-bottle-medical",
            "font-awesome-solid:vial",
            "font-awesome-solid:pills",
            "font-awesome-solid:capsules",
        ],
        &[
            "lucide:bed",
            "font-awesome-solid:mattress-pillow",
            "font-awesome-solid:bed-pulse",
        ],
        &[
            "lucide:shirt",
            "font-awesome-solid:vest",
            "font-awesome-solid:vest-patches",
        ],
        &["lucide:gamepad", "bootstrap:controller", "lucide:joystick"],
        &[
            "lucide:disc",
            "bootstrap:vinyl",
            "font-awesome-solid:compact-disc",
        ],
        &[
            "lucide:mail",
            "bootstrap:mailbox",
            "bootstrap:envelope-at",
            "font-awesome-solid:envelope-open-text",
        ],
        &[
            "font-awesome-solid:comment-dots",
            "font-awesome-solid:comment-medical",
            "font-awesome-solid:comment-sms",
            "font-awesome-solid:comments",
            "bootstrap:chat-left-quote",
        ],
        &[
            "bootstrap:intersect",
            "bootstrap:union",
            "bootstrap:exclude",
        ],
        &[
            "bootstrap:type-h1",
            "bootstrap:type-h2",
            "font-awesome-solid:text-height",
        ],
        &[
            "font-awesome-solid:building-user",
            "font-awesome-solid:building-ngo",
            "font-awesome-solid:building-wheat",
            "lucide:building-2",
        ],
        &[
            "font-awesome-solid:people-group",
            "font-awesome-solid:people-line",
            "lucide:users",
        ],
        &[
            "font-awesome-solid:user-doctor",
            "font-awesome-solid:user-nurse",
            "font-awesome-solid:user-astronaut",
            "font-awesome-solid:user-secret",
        ],
        &[
            "font-awesome-solid:face-frown-open",
            "font-awesome-solid:face-frown",
            "font-awesome-solid:face-sad-tear",
            "font-awesome-solid:face-sad-cry",
        ],
        &[
            "font-awesome-solid:face-smile",
            "lucide:laugh",
            "bootstrap:emoji-wink",
            "font-awesome-solid:face-grin-wink",
        ],
        &[
            "font-awesome-solid:faucet",
            "font-awesome-solid:faucet-drip",
        ],
        &["lucide:plug", "bootstrap:outlet", "lucide:zap"],
        &[
            "font-awesome-solid:seedling",
            "lucide:sprout",
            "font-awesome-solid:sun-plant-wilt",
        ],
        &[
            "lucide:file-text",
            "bootstrap:file-earmark-diff",
            "bootstrap:file-earmark-break",
            "font-awesome-solid:file-excel",
            "font-awesome-solid:file-powerpoint",
            "font-awesome-solid:file-zipper",
        ],
        &[
            "lucide:hard-drive",
            "bootstrap:device-ssd",
            "bootstrap:usb-drive",
        ],
        &[
            "bootstrap:pc-display",
            "bootstrap:pc",
            "lucide:monitor",
            "lucide:laptop",
        ],
        &[
            "lucide:brush",
            "lucide:paintbrush-2",
            "font-awesome-solid:marker",
            "lucide:highlighter",
        ],
        &["lucide:egg", "lucide:egg-fried"],
        &[
            "font-awesome-solid:person-walking-arrow-right",
            "font-awesome-solid:person-walking-arrow-loop-left",
            "font-awesome-solid:person-walking-dashed-line-arrow-right",
            "font-awesome-solid:person-walking",
        ],
        &[
            "lucide:cloud",
            "bootstrap:clouds",
            "lucide:cloud-rain",
            "lucide:cloud-snow",
            "bootstrap:cloud-lightning-rain",
        ],
        &["bootstrap:pentagon", "bootstrap:heptagon", "lucide:hexagon"],
        &[
            "lucide:book-open",
            "bootstrap:bookshelf",
            "heroicons-outline:archive-box",
        ],
        &["lucide:calendar", "font-awesome-solid:timeline"],
        &["lucide:camera", "heroicons-outline:video-camera"],
        &[
            "lucide:mail",
            "bootstrap:postcard",
            "bootstrap:envelope-heart",
            "bootstrap:envelope-paper",
        ],
        &[
            "lucide:car",
            "font-awesome-solid:car-crash",
            "font-awesome-solid:car-side",
        ],
        &["lucide:box", "heroicons-outline:archive-box"],
        &["lucide:cloud-lightning", "bootstrap:thunderbolt"],
        &["lucide:paintbrush-2", "lucide:paintbrush"],
        &[
            "lucide:lamp-desk",
            "lucide:lamp-floor",
            "lucide:lamp-wall-up",
        ],
        &["lucide:clipboard-list", "bootstrap:clipboard"],
        &["lucide:award", "lucide:medal", "lucide:trophy"],
        &["lucide:book", "lucide:book-open"],
        &[
            "lucide:building",
            "lucide:building-2",
            "font-awesome-solid:city",
        ],
        &["lucide:expand", "lucide:maximize"],
        &["lucide:shield", "lucide:shield-check"],
        &["lucide:sword", "lucide:swords"],
        &["lucide:smartphone", "lucide:phone"],
        &["lucide:snowflake", "lucide:cloud-snow"],
        &[
            "font-awesome-solid:flask",
            "lucide:flask-round",
            "lucide:flask-conical",
        ],
        &["font-awesome-solid:message", "lucide:message-circle"],
        &["bootstrap:houses", "lucide:home"],
        &["octicons:pulse-16", "lucide:heart-pulse"],
        &["octicons:law-16", "lucide:scale"],
        &["heroicons-mini-solid:paper-airplane", "lucide:send"],
        &["octicons:note-16", "lucide:sticky-note"],
        &["lucide:phone-outgoing", "lucide:phone", "lucide:smartphone"],
        &["lucide:voicemail", "lucide:phone-outgoing"],
        &["font-awesome-solid:fan", "lucide:fan"],
        &["font-awesome-solid:plane-arrival", "lucide:plane"],
        &["bootstrap:train-freight-front", "lucide:train"],
        &["bootstrap:minecart", "bootstrap:train-freight-front"],
        &["font-awesome-solid:face-angry", "lucide:frown"],
        &["font-awesome-solid:house-chimney-crack", "lucide:home"],
        &["font-awesome-solid:user-graduate", "lucide:graduation-cap"],
        &["font-awesome-solid:whiskey-glass", "lucide:wine"],
        &["bootstrap:person-vcard", "lucide:contact"],
        &[
            "font-awesome-solid:chess-rook",
            "font-awesome-solid:chess-king",
        ],
        &[
            "font-awesome-solid:chess-pawn",
            "font-awesome-solid:chess-rook",
            "font-awesome-solid:chess-king",
        ],
        &["lucide:folder-lock", "lucide:file-key", "lucide:lock"],
        &["lucide:cloud-off", "lucide:cloud"],
        &["lucide:bell-ring", "lucide:bell"],
        &["lucide:calendar-clock", "lucide:calendar", "lucide:clock"],
        &[
            "lucide:layout-dashboard",
            "lucide:layout-template",
            "lucide:sidebar",
        ],
        &["lucide:unlink", "lucide:link"],
        &["lucide:archive-restore", "lucide:archive"],
        &["lucide:timer-reset", "lucide:timer"],
        &["font-awesome-solid:scale-unbalanced-flip", "lucide:scale"],
        &["lucide:cast", "lucide:monitor"],
        &[
            "font-awesome-solid:sack-xmark",
            "font-awesome-solid:sack-dollar",
        ],
        &["lucide:file-terminal", "lucide:terminal"],
        &["lucide:list-music", "lucide:music"],
        &["lucide:sun-snow", "lucide:snowflake", "lucide:cloud-snow"],
        &[
            "lucide:dices",
            "lucide:dice-5",
            "font-awesome-solid:dice-d-20",
        ],
        &["lucide:server-off", "lucide:server"],
        &["lucide:equal-not", "lucide:equal"],
        &["lucide:sun-moon", "lucide:sun", "lucide:moon"],
        &["font-awesome-solid:arrow-trend-up", "lucide:trending-up"],
        &["octicons:organization-16", "lucide:users"],
        &[
            "font-awesome-solid:handshake-simple-slash",
            "font-awesome-solid:handshake",
        ],
        &[
            "lucide:bed",
            "lucide:bed-single",
            "lucide:bed-double",
            "font-awesome-solid:mattress-pillow",
            "font-awesome-solid:bed-pulse",
        ],
        &["lucide:cross", "lucide:plus", "font-awesome-solid:cross"],
        &["font-awesome-solid:0", "lucide:circle"],
        &["font-awesome-solid:1", "font-awesome-solid:7"],
        &["font-awesome-solid:6", "font-awesome-solid:9"],
        &[
            "font-awesome-solid:bars",
            "lucide:list",
            "lucide:align-left",
            "lucide:align-center",
            "lucide:align-right",
        ],
        &[
            "font-awesome-solid:box-tissue",
            "lucide:box",
            "lucide:package",
        ],
        &[
            "font-awesome-solid:book-medical",
            "lucide:book",
            "lucide:book-open",
            "font-awesome-solid:book-bible",
            "font-awesome-solid:book-quran",
            "font-awesome-solid:book-atlas",
        ],
        &[
            "font-awesome-solid:child-reaching",
            "font-awesome-solid:child",
            "font-awesome-solid:children",
            "font-awesome-solid:person",
            "font-awesome-solid:person-arrow-up-from-line",
        ],
        &[
            "font-awesome-solid:business-time",
            "lucide:briefcase",
            "lucide:clock",
        ],
        &[
            "font-awesome-solid:arrow-up-from-water-pump",
            "font-awesome-solid:faucet",
            "font-awesome-solid:faucet-drip",
        ],
        &[
            "font-awesome-solid:check-to-slot",
            "font-awesome-solid:person-booth",
            "lucide:box",
            "font-awesome-solid:box-open",
        ],
        &[
            "lucide:baseline",
            "font-awesome-solid:underline",
            "font-awesome-solid:bold",
        ],
        &[
            "octicons:apps-16",
            "lucide:grid",
            "bootstrap:grid-3x3",
            "lucide:layout-dashboard",
        ],
        &["lipis-flag-icons-4-x-3:ad", "lipis-flag-icons-4-x-3:ro"],
        &[
            "lipis-flag-icons-4-x-3:ae",
            "lipis-flag-icons-4-x-3:jo",
            "lipis-flag-icons-4-x-3:sd",
        ],
        &["lipis-flag-icons-4-x-3:bh", "lipis-flag-icons-4-x-3:qa"],
        &["lipis-flag-icons-4-x-3:bf", "lipis-flag-icons-4-x-3:gh"],
        &["lipis-flag-icons-4-x-3:az", "lipis-flag-icons-4-x-3:uz"],
        &["bootstrap:bricks", "font-awesome-solid:trowel-bricks"],
        &[
            "bootstrap:ev-front",
            "lucide:car",
            "font-awesome-solid:taxi",
            "font-awesome-solid:car-side",
            "font-awesome-solid:charging-station",
        ],
        &["bootstrap:ev-front", "font-awesome-solid:train-tram"],
        &[
            "bootstrap:earbuds",
            "lucide:headphones",
            "font-awesome-solid:headset",
            "lucide:ear",
        ],
        &["bootstrap:nut", "lucide:hexagon", "lucide:settings"],
        &[
            "bootstrap:cone-striped",
            "bootstrap:cone",
            "font-awesome-solid:road-barrier",
        ],
        &[
            "bootstrap:gender-female",
            "bootstrap:gender-male",
            "font-awesome-solid:transgender",
            "font-awesome-solid:person-half-dress",
            "lucide:circle",
        ],
        &[
            "bootstrap:soundwave",
            "lucide:activity",
            "lucide:heart-pulse",
            "octicons:pulse-16",
        ],
        &["bootstrap:suit-club", "lucide:clover", "lucide:flower"],
        &["bootstrap:suit-spade", "lucide:heart"],
        &["lucide:diamond", "lucide:square", "lucide:box"],
        &["bootstrap:router", "bootstrap:modem", "lucide:wifi"],
        &[
            "bootstrap:music-player",
            "lucide:radio",
            "bootstrap:boombox",
            "lucide:smartphone",
            "lucide:play",
        ],
        &["bootstrap:wrench-adjustable", "lucide:wrench"],
        &[
            "bootstrap:paint-bucket",
            "lucide:brush",
            "lucide:paintbrush",
            "lucide:paintbrush-2",
            "font-awesome-solid:paint-roller",
            "font-awesome-solid:bucket",
        ],
        &[
            "bootstrap:easel-3",
            "font-awesome-solid:chalkboard",
            "lucide:monitor",
            "bootstrap:projector",
            "bootstrap:easel",
        ],
        &[
            "bootstrap:truck-flatbed",
            "lucide:truck",
            "font-awesome-solid:truck-pickup",
            "font-awesome-solid:cart-flatbed",
        ],
        &["font-awesome-solid:cookie-bite", "lucide:cookie"],
        &[
            "font-awesome-solid:democrat",
            "font-awesome-solid:horse",
            "font-awesome-solid:cow",
            "lucide:piggy-bank",
            "font-awesome-solid:hippo",
        ],
        &[
            "font-awesome-solid:gopuram",
            "font-awesome-solid:vihara",
            "font-awesome-solid:tower-observation",
            "font-awesome-solid:tower-cell",
        ],
        &[
            "font-awesome-solid:greater-than-equal",
            "font-awesome-solid:greater-than",
            "lucide:equal",
        ],
        &[
            "font-awesome-solid:face-smile",
            "lucide:music",
            "lucide:music-2",
            "bootstrap:music-player",
        ],
        &["lucide:thermometer-sun", "lucide:flame", "lucide:sun"],
        &[
            "font-awesome-solid:handshake-angle",
            "lucide:heart-handshake",
            "font-awesome-solid:handshake",
            "font-awesome-solid:hands-holding-circle",
        ],
        &["bootstrap:tools", "lucide:hammer"],
        &["bootstrap:tools", "lucide:wrench"],
        &["bootstrap:tools", "lucide:axe"],
        &["bootstrap:tools", "lucide:scissors"],
        &["bootstrap:tools", "lucide:shovel"],
        &["bootstrap:tools", "font-awesome-solid:paint-roller"],
        &["bootstrap:tools", "font-awesome-solid:paperclip"],
        &["bootstrap:tools", "lucide:pin"],
        &["bootstrap:tools", "font-awesome-solid:fire-extinguisher"],
        &["bootstrap:tools", "font-awesome-solid:spray-can"],
        &["bootstrap:tools", "font-awesome-solid:gears"],
        &["bootstrap:tools", "font-awesome-solid:compass-drafting"],
        &["bootstrap:tools", "lucide:cog"],
        &["bootstrap:tools", "font-awesome-solid:screwdriver"],
        &["bootstrap:tools", "font-awesome-solid:toolbox"],
        &["bootstrap:tools", "font-awesome-solid:life-ring"],
        &["bootstrap:tools", "font-awesome-solid:mortar-pestle"],
        &["bootstrap:tools", "font-awesome-solid:weight-hanging"],
        &["bootstrap:tools", "font-awesome-solid:oil-well"],
        &["bootstrap:tools", "font-awesome-solid:trowel"],
        &["bootstrap:tools", "font-awesome-solid:trowel-bricks"],
        &["bootstrap:tools", "font-awesome-solid:pen-nib"],
        &["bootstrap:tools", "lucide:paintbrush-2"],
        &["bootstrap:tools", "font-awesome-solid:screwdriver-wrench"],
        &["bootstrap:tools", "font-awesome-solid:tape"],
        &["bootstrap:tools", "font-awesome-solid:bore-hole"],
        &["bootstrap:tools", "font-awesome-solid:cubes-stacked"],
        &["bootstrap:tools", "bootstrap:binoculars"],
        &["bootstrap:tools", "lucide:lasso"],
        &["bootstrap:tools", "lucide:gauge"],
        &[
            "bootstrap:tools",
            "font-awesome-solid:arrow-up-from-water-pump",
        ],
        &["bootstrap:tools", "bootstrap:nut"],
        &["bootstrap:tools", "bootstrap:wrench-adjustable"],
        &["bootstrap:tools", "bootstrap:paint-bucket"],
        &["lucide:heart", "lucide:target"],
        &["font-awesome-solid:cookie-bite", "lucide:utensils"],
        &["font-awesome-solid:cookie-bite", "lucide:apple"],
        &["font-awesome-solid:cookie-bite", "lucide:banana"],
        &["font-awesome-solid:cookie-bite", "lucide:cherry"],
        &["font-awesome-solid:cookie-bite", "lucide:grape"],
        &["font-awesome-solid:cookie-bite", "lucide:citrus"],
        &["font-awesome-solid:cookie-bite", "lucide:carrot"],
        &["font-awesome-solid:cookie-bite", "lucide:egg"],
        &["font-awesome-solid:cookie-bite", "lucide:drumstick"],
        &["font-awesome-solid:cookie-bite", "lucide:croissant"],
        &["font-awesome-solid:cookie-bite", "lucide:cake"],
        &["font-awesome-solid:cookie-bite", "lucide:ice-cream"],
        &["font-awesome-solid:cookie-bite", "lucide:pizza"],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:cheese",
        ],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:hotdog",
        ],
        &["font-awesome-solid:cookie-bite", "lucide:chef-hat"],
        &["font-awesome-solid:cookie-bite", "font-awesome-solid:spoon"],
        &["font-awesome-solid:cookie-bite", "lucide:microwave"],
        &["font-awesome-solid:cookie-bite", "lucide:refrigerator"],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:fire-burner",
        ],
        &["font-awesome-solid:cookie-bite", "font-awesome-solid:sink"],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:bread-slice",
        ],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:pepper-hot",
        ],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:bowl-rice",
        ],
        &["font-awesome-solid:cookie-bite", "font-awesome-solid:jar"],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:blender",
        ],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:kitchen-set",
        ],
        &["font-awesome-solid:cookie-bite", "font-awesome-solid:bacon"],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:burger",
        ],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:bottle-water",
        ],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:plate-wheat",
        ],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:jar-wheat",
        ],
        &["font-awesome-solid:cookie-bite", "lucide:egg-fried"],
        &[
            "font-awesome-solid:cookie-bite",
            "font-awesome-solid:bowl-food",
        ],
        &["font-awesome-solid:cookie-bite", "lucide:bone"],
        &["font-awesome-solid:cookie-bite", "lucide:cog"],
    ];
    GROUPS
        .iter()
        .any(|group| group.contains(&a) && group.contains(&b))
}

pub fn compatible(a: &Candidate, b: &Candidate) -> bool {
    let a = a.association;
    let b = b.association;
    a.icon_key != b.icon_key
        && a.icon != b.icon
        && a.hanzi != b.hanzi
        && !similar_icons(a.icon_key, b.icon_key)
        && !associated(a.icon_key, b.hanzi)
        && !associated(b.icon_key, a.hanzi)
}

#[cfg(test)]
mod mapping_pass_02_tests {
    use super::similar_icons;

    #[test]
    fn new_mapping_confusions_are_excluded_in_both_directions() {
        assert!(similar_icons("font-awesome-solid:hot-tub-person", "lucide:bath"));
        assert!(similar_icons("lucide:bath", "font-awesome-solid:hot-tub-person"));
        assert!(similar_icons("font-awesome-solid:hot-tub-person", "lucide:shower-head"));
        assert!(similar_icons("lucide:shower-head", "font-awesome-solid:hot-tub-person"));
        assert!(similar_icons("font-awesome-solid:image-portrait", "font-awesome-solid:id-card"));
        assert!(similar_icons("font-awesome-solid:id-card", "font-awesome-solid:image-portrait"));
        assert!(similar_icons("font-awesome-solid:image-portrait", "bootstrap:person-vcard"));
        assert!(similar_icons("bootstrap:person-vcard", "font-awesome-solid:image-portrait"));
        assert!(similar_icons("font-awesome-solid:image-portrait", "lucide:image"));
        assert!(similar_icons("lucide:image", "font-awesome-solid:image-portrait"));
        assert!(similar_icons("font-awesome-solid:image-portrait", "lucide:camera"));
        assert!(similar_icons("lucide:camera", "font-awesome-solid:image-portrait"));
        assert!(similar_icons("font-awesome-solid:vials", "font-awesome-solid:vial"));
        assert!(similar_icons("font-awesome-solid:vial", "font-awesome-solid:vials"));
        assert!(similar_icons("font-awesome-solid:vials", "lucide:pipette"));
        assert!(similar_icons("lucide:pipette", "font-awesome-solid:vials"));
        assert!(similar_icons("lucide:rectangle-horizontal", "lucide:square"));
        assert!(similar_icons("lucide:square", "lucide:rectangle-horizontal"));
        assert!(similar_icons("font-awesome-solid:ship", "font-awesome-solid:ferry"));
        assert!(similar_icons("font-awesome-solid:ferry", "font-awesome-solid:ship"));
        assert!(similar_icons("font-awesome-solid:mug-hot", "lucide:coffee"));
        assert!(similar_icons("lucide:coffee", "font-awesome-solid:mug-hot"));
        assert!(similar_icons("lucide:glass-water", "font-awesome-solid:whiskey-glass"));
        assert!(similar_icons("font-awesome-solid:whiskey-glass", "lucide:glass-water"));
        assert!(similar_icons("font-awesome-solid:warehouse", "font-awesome-solid:building-wheat"));
        assert!(similar_icons("font-awesome-solid:building-wheat", "font-awesome-solid:warehouse"));
        assert!(similar_icons("lucide:leaf", "lucide:tree-deciduous"));
        assert!(similar_icons("lucide:tree-deciduous", "lucide:leaf"));
        assert!(similar_icons("font-awesome-solid:wheat-awn", "font-awesome-solid:plate-wheat"));
        assert!(similar_icons("font-awesome-solid:plate-wheat", "font-awesome-solid:wheat-awn"));
        assert!(similar_icons("font-awesome-solid:wheat-awn", "font-awesome-solid:jar-wheat"));
        assert!(similar_icons("font-awesome-solid:jar-wheat", "font-awesome-solid:wheat-awn"));
        assert!(similar_icons("lucide:graduation-cap", "font-awesome-solid:user-graduate"));
        assert!(similar_icons("font-awesome-solid:user-graduate", "lucide:graduation-cap"));
        assert!(similar_icons("lucide:graduation-cap", "font-awesome-solid:school"));
        assert!(similar_icons("font-awesome-solid:school", "lucide:graduation-cap"));
        assert!(similar_icons("lucide:graduation-cap", "lucide:book-open"));
        assert!(similar_icons("lucide:book-open", "lucide:graduation-cap"));
        assert!(similar_icons("lucide:book-open", "lucide:book"));
        assert!(similar_icons("lucide:book", "lucide:book-open"));
        assert!(similar_icons("lucide:book-open", "font-awesome-solid:book-open-reader"));
        assert!(similar_icons("font-awesome-solid:book-open-reader", "lucide:book-open"));
        assert!(similar_icons("font-awesome-solid:user-nurse", "font-awesome-solid:user-doctor"));
        assert!(similar_icons("font-awesome-solid:user-doctor", "font-awesome-solid:user-nurse"));
        assert!(similar_icons("font-awesome-solid:user-nurse", "font-awesome-solid:hand-holding-medical"));
        assert!(similar_icons("font-awesome-solid:hand-holding-medical", "font-awesome-solid:user-nurse"));
        assert!(similar_icons("lucide:code", "font-awesome-solid:file-code"));
        assert!(similar_icons("font-awesome-solid:file-code", "lucide:code"));
        assert!(similar_icons("lucide:code", "lucide:file-terminal"));
        assert!(similar_icons("lucide:file-terminal", "lucide:code"));
    }
}

#[cfg(test)]
mod mapping_pass_03_tests {
    use super::similar_icons;

    #[test]
    fn new_mapping_confusions_are_excluded_in_both_directions() {
        assert!(similar_icons("font-awesome-solid:bong", "lucide:flask-conical"));
        assert!(similar_icons("lucide:flask-conical", "font-awesome-solid:bong"));
        assert!(similar_icons("font-awesome-solid:bong", "lucide:flask-round"));
        assert!(similar_icons("lucide:flask-round", "font-awesome-solid:bong"));
        assert!(similar_icons("font-awesome-solid:bong", "font-awesome-solid:flask"));
        assert!(similar_icons("font-awesome-solid:flask", "font-awesome-solid:bong"));
        assert!(similar_icons("font-awesome-solid:head-side-cough-slash", "font-awesome-solid:head-side-cough"));
        assert!(similar_icons("font-awesome-solid:head-side-cough", "font-awesome-solid:head-side-cough-slash"));
        assert!(similar_icons("font-awesome-solid:head-side-cough-slash", "font-awesome-solid:head-side-virus"));
        assert!(similar_icons("font-awesome-solid:head-side-virus", "font-awesome-solid:head-side-cough-slash"));
        assert!(similar_icons("font-awesome-solid:head-side-cough-slash", "font-awesome-solid:mask-face"));
        assert!(similar_icons("font-awesome-solid:mask-face", "font-awesome-solid:head-side-cough-slash"));
        assert!(similar_icons("bootstrap:usb-c", "lucide:usb"));
        assert!(similar_icons("lucide:usb", "bootstrap:usb-c"));
        assert!(similar_icons("bootstrap:usb-c", "bootstrap:usb-drive"));
        assert!(similar_icons("bootstrap:usb-drive", "bootstrap:usb-c"));
        assert!(similar_icons("lucide:monitor-speaker", "lucide:monitor"));
        assert!(similar_icons("lucide:monitor", "lucide:monitor-speaker"));
        assert!(similar_icons("lucide:monitor-speaker", "lucide:speaker"));
        assert!(similar_icons("lucide:speaker", "lucide:monitor-speaker"));
        assert!(similar_icons("lucide:monitor-speaker", "lucide:headphones"));
        assert!(similar_icons("lucide:headphones", "lucide:monitor-speaker"));
        assert!(similar_icons("lucide:monitor-speaker", "lucide:radio"));
        assert!(similar_icons("lucide:radio", "lucide:monitor-speaker"));
        assert!(similar_icons("octicons:mirror-24", "bootstrap:symmetry-horizontal"));
        assert!(similar_icons("bootstrap:symmetry-horizontal", "octicons:mirror-24"));
        assert!(similar_icons("heroicons-outline:building-office", "lucide:building"));
        assert!(similar_icons("lucide:building", "heroicons-outline:building-office"));
        assert!(similar_icons("heroicons-outline:building-office", "lucide:building-2"));
        assert!(similar_icons("lucide:building-2", "heroicons-outline:building-office"));
        assert!(similar_icons("heroicons-outline:building-office", "font-awesome-solid:building-user"));
        assert!(similar_icons("font-awesome-solid:building-user", "heroicons-outline:building-office"));
        assert!(similar_icons("heroicons-outline:building-office", "font-awesome-solid:building-ngo"));
        assert!(similar_icons("font-awesome-solid:building-ngo", "heroicons-outline:building-office"));
        assert!(similar_icons("octicons:browser-24", "bootstrap:window"));
        assert!(similar_icons("bootstrap:window", "octicons:browser-24"));
        assert!(similar_icons("octicons:browser-24", "bootstrap:shop-window"));
        assert!(similar_icons("bootstrap:shop-window", "octicons:browser-24"));
        assert!(similar_icons("bootstrap:border-outer", "lucide:square"));
        assert!(similar_icons("lucide:square", "bootstrap:border-outer"));
        assert!(similar_icons("bootstrap:border-outer", "lucide:rectangle-horizontal"));
        assert!(similar_icons("lucide:rectangle-horizontal", "bootstrap:border-outer"));
        assert!(similar_icons("lucide:arrow-left-right", "font-awesome-solid:arrows-left-right-to-line"));
        assert!(similar_icons("font-awesome-solid:arrows-left-right-to-line", "lucide:arrow-left-right"));
        assert!(similar_icons("font-awesome-solid:file-signature", "font-awesome-solid:signature"));
        assert!(similar_icons("font-awesome-solid:signature", "font-awesome-solid:file-signature"));
        assert!(similar_icons("font-awesome-solid:file-signature", "font-awesome-solid:file-contract"));
        assert!(similar_icons("font-awesome-solid:file-contract", "font-awesome-solid:file-signature"));
        assert!(similar_icons("font-awesome-solid:microphone-slash", "lucide:speaker"));
        assert!(similar_icons("lucide:speaker", "font-awesome-solid:microphone-slash"));
        assert!(similar_icons("lucide:clock", "lucide:watch"));
        assert!(similar_icons("lucide:watch", "lucide:clock"));
        assert!(similar_icons("lucide:clock", "lucide:alarm-clock"));
        assert!(similar_icons("lucide:alarm-clock", "lucide:clock"));
    }
}

#[cfg(test)]
mod mapping_pass_04_tests {
    use super::similar_icons;

    #[test]
    fn new_mapping_confusions_are_excluded_in_both_directions() {
        assert!(similar_icons("font-awesome-solid:tty", "lucide:phone"));
        assert!(similar_icons("lucide:phone", "font-awesome-solid:tty"));
        assert!(similar_icons("font-awesome-solid:tty", "lucide:keyboard"));
        assert!(similar_icons("lucide:keyboard", "font-awesome-solid:tty"));
        assert!(similar_icons("font-awesome-solid:vial-virus", "font-awesome-solid:virus"));
        assert!(similar_icons("font-awesome-solid:virus", "font-awesome-solid:vial-virus"));
        assert!(similar_icons("font-awesome-solid:vial-virus", "font-awesome-solid:viruses"));
        assert!(similar_icons("font-awesome-solid:viruses", "font-awesome-solid:vial-virus"));
        assert!(similar_icons("font-awesome-solid:vial-virus", "font-awesome-solid:lungs-virus"));
        assert!(similar_icons("font-awesome-solid:lungs-virus", "font-awesome-solid:vial-virus"));
        assert!(similar_icons("font-awesome-solid:vial-virus", "font-awesome-solid:head-side-virus"));
        assert!(similar_icons("font-awesome-solid:head-side-virus", "font-awesome-solid:vial-virus"));
        assert!(similar_icons("font-awesome-solid:vial-virus", "lucide:flask-conical"));
        assert!(similar_icons("lucide:flask-conical", "font-awesome-solid:vial-virus"));
    }
}
