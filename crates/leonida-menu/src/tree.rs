//! GHST Trainer's pages, laid out as VIper's trainer lays out its menu (viper-community/viper,
//! `mods/examples/trainer/src/lib.rs`): Spawn vehicle, Player, Vehicle, Weapons, World, in VIper's order and with
//! VIper's rows, then the pages GHST keeps from leonida-trainer (wanted level, time, teleports) and Settings. The
//! backend behind them: the menu's own size and settings, [`GameActions`] for what is done in the title.
//!
//! A row the game actions cannot do in this run stays on its page, dimmed, with the reason as its help (and in
//! `ghst-trainer.log`).
//!
//! Modified 2026-11-30 for GHST Trainer (from leonida-trainer): VIper's layout and rows; the vehicle and weapon
//! lists from [`crate::catalog`]. Original: ProjectLeonida/mandy 17d47959, d3d12/crates/leonida-menu/src/tree.rs
//! (GPL-3.0-or-later).

use std::sync::OnceLock;

use crate::actions::GameActions;
use crate::catalog::{VEHICLES, WEAPONS};
use crate::classes::{Class, Group, class_of, group_of};
use crate::kit::{
    BRAKE_LABELS, BUCKME_PRESETS, ENGINE_LABELS, NEON_LABELS, PAINT_1_LABELS, PAINT_2_LABELS,
    PAINT_3_LABELS, RIM_PREFIX, SUSPENSION_LABELS, TINT_LABELS, TRANSMISSION_LABELS, WHEEL_LABELS,
};
use crate::knobs;
use crate::model::{Backend, Id, Item, Kind, Page, Value};
use crate::peds::{self, PEDS, PINNED};

const PLAYER: usize = 0;
const CHARACTER: usize = 1;
const WEAPONS_PAGE: usize = 2;
const VEHICLES_PAGE: usize = 3;
const MOTORBIKES_PAGE: usize = 4;
const BOATS_PAGE: usize = 5;
const AIRCRAFT_PAGE: usize = 6;
const TELEPORT: usize = 7;
const WORLD: usize = 8;
const SETTINGS: usize = 9;
const WEATHER: usize = 10;
const TIME: usize = 11;
const CUSTOMIZE: usize = 12;
const INFO: usize = 13;
const ATTRIBUTES: usize = 14;
const MONEY: usize = 15;
const VEHICLE_MORE: usize = 16;
const RIMS_PAGE: usize = 17;
const PAGES: usize = RIMS_PAGE + 1;
const TABS: usize = SETTINGS + 1;

pub const SIDE_LABELS: [&str; 2] = ["Right", "Left"];
pub const MOTION_LABELS: [&str; 3] = ["Full", "Reduced", "Off"];
pub const RELATIONSHIP_LABELS: [&str; 5] = [
    "Story",
    "1/4 - Running on Empty",
    "2/4 - Not So Hot",
    "3/4 - Crazy in Love",
    "4/4 - Hot Together",
];
pub const CRIMINAL_LABELS: [&str; 5] = [
    "Story",
    "1/4 - Psycho",
    "2/4 - Violent",
    "3/4 - Hardened",
    "4/4 - Professional",
];
pub const GIVE_TO: [&str; 2] = ["On me", "On floor"];
/// Vehicles tab > Spawn mode (v0.5.3): index 0 in front of you, 1 inside (driver's seat, engine on).
pub const SPAWN_MODES: [&str; 2] = ["In front", "Inside"];
/// World > Traffic level and Pedestrian level (v0.5.5): index 1, Medium, is the game's own density.
pub const LEVEL_LABELS: [&str; 3] = ["Low", "Medium", "High"];
pub const GRAVITY_LABELS: [&str; 4] = ["Normal", "Low", "Very low", "None"];
pub const LIGHT_LABELS: [&str; 3] = ["Normal", "Always on", "Off"];
/// Money amounts for Player > Money (ONLINE/RISKY).
/// Player > Money: the preset buttons (acedeeno, v0.5.0): (row id, label, amount). Each adds its amount at once.
pub const MONEY_PRESETS: [(&str, &str, i64); 8] = [
    ("money.add.10000", "+$10,000", 10_000),
    ("money.add.20000", "+$20,000", 20_000),
    ("money.add.30000", "+$30,000", 30_000),
    ("money.add.40000", "+$40,000", 40_000),
    ("money.add.100000", "+$100,000", 100_000),
    ("money.add.200000", "+$200,000", 200_000),
    ("money.add.500000", "+$500,000", 500_000),
    ("money.add.1000000", "+$1,000,000", 1_000_000),
];

pub const NEON_ZONE_HELP: &str = "开启时安装第一套霓虹灯套件并显示灯光；关闭时请求游戏隐藏霓虹灯（SUPPRESS_NEONS_ON_VEHICLE）。本作的一套霓虹灯会同时点亮所有区域，因此前部、两侧和后部会一起切换。未经测试，可能无效。";
/// gta6master's attribute names (`src/app.cpp:528`), in its order.
pub const ATTRIBUTE_LABELS: [&str; 4] = ["Health", "Stamina", "Melee", "Focus"];
/// ViceMenu's cheat weapon sets (`menu/menu.cpp:110-112`): row id, label, the collection's name.
pub const WEAPON_SETS: [(&str, &str, &str); 4] = [
    (
        "more.weapons_basic",
        "Weapon set: Basic",
        "LOADOUT_CHEAT_BASIC_WEAPONS",
    ),
    (
        "more.weapons_gunslinger",
        "Weapon set: Gunslinger",
        "LOADOUT_CHEAT_GUNSLINGER_WEAPONS",
    ),
    (
        "more.weapons_heavy",
        "Weapon set: Heavy",
        "LOADOUT_CHEAT_HEAVY_WEAPONS",
    ),
    (
        "more.weapons_stealth",
        "Weapon set: Stealth",
        "LOADOUT_CHEAT_STEALTH_WEAPONS",
    ),
];

/// The weather types VIper's World > Weather page offers: the names this game's code and weather data use, with the
/// joaat hash of each (VIper's `viper-layout` `WEATHER_NAMES`).
pub const WEATHERS: [(&str, u32); 19] = [
    ("Sunny", 0x614A_1F91),
    ("Clear", 0x36A8_3D84),
    ("Misty", 0x5974_E8E5),
    ("Fog", 0xD61B_DE01),
    ("Clouds", 0x30FD_AF5C),
    ("Overcast", 0xBB89_8D2D),
    ("Dark overcast", 0x19D4_F1D9),
    ("Drizzle", 0x995C_7F44),
    ("Shower", 0xE726_79D5),
    ("Rain", 0x54A6_9840),
    ("Thunder", 0xB677_829F),
    ("Thunderstorm", 0x7C1C_4A13),
    ("Hurricane", 0x320D_0951),
    ("Hail", 0x75A9_E268),
    ("Sandstorm", 0xB17F_6111),
    // v0.4.0: the earlier games' names, offered only if this game's weather table has them (the row says so if not).
    ("Extra sunny", 0x97AA_0A79),
    ("Foggy", 0xAE73_7644),
    ("Smog", 0x10DC_F4B5),
    ("Windy", 0x7877_710D),
];
const WEATHER_LABELS: [&str; 19] = {
    let mut out = [""; 19];
    let mut i = 0;
    while i < 19 {
        out[i] = WEATHERS[i].0;
        i += 1;
    }
    out
};

/// The prefix of a vehicle row's id; the rest is the model's name.
pub const MODEL_PREFIX: &str = "model.";
/// The prefix of a weapon row's id; the rest is its item hash in hex.
pub const WEAPON_PREFIX: &str = "weapon.";

/// VIper's times of day on the World page: label, hour.
pub const TIMES: [(&str, &str, i32); 4] = [
    ("world.morning", "Morning", 8),
    ("world.noon", "Noon", 12),
    ("world.evening", "Evening", 19),
    ("world.night", "Night", 0),
];

static EXTRA_MODELS: OnceLock<Vec<String>> = OnceLock::new();

/// Models from `ghst-trainer-vehicles.txt`, listed first on the Spawn vehicle page (once, before the menu is made;
/// later calls change nothing). Names are trimmed and lower-cased.
pub fn set_vehicle_models(names: &[String]) {
    let _ = EXTRA_MODELS.set(names.to_vec());
}

/// The item hash of a weapon row's id.
pub fn weapon_hash(id: &str) -> Option<u32> {
    u32::from_str_radix(id.strip_prefix(WEAPON_PREFIX)?, 16).ok()
}

/// The items' texts live as long as the process: leaked once, when the pages are made.
pub(crate) fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// The Spawn vehicle rows: the user's list (its own names), then every model the title has, by the name it shows.
fn vehicle_items<'a>(extra: impl Iterator<Item = &'a str>) -> Vec<Item> {
    let mut seen: Vec<String> = Vec::new();
    let mut items = Vec::new();
    let mut add = |model: &str, label: Option<&'static str>| {
        let model = model.trim().to_ascii_lowercase();
        if model.is_empty() || seen.contains(&model) {
            return;
        }
        let id = leak(format!("{MODEL_PREFIX}{model}"));
        let label = label.unwrap_or(&id[MODEL_PREFIX.len()..]);
        let help = leak(match class_of(&model) {
            Class::Boat => format!(
                "使用游戏自身的载具生成功能，在你附近（40 米内）的开阔水域生成 {label}（{model}）；不会生成在陆地上。按左右键翻页。"
            ),
            Class::Aircraft { floats: true } => format!(
                "使用游戏自身的载具生成功能，在你前方生成 {label}（{model}）；它能漂浮，也可在水上生成。按左右键翻页。"
            ),
            Class::Aircraft { floats: false } => format!(
                "使用游戏自身的载具生成功能，在你前方生成 {label}（{model}）；仅限陆地。按左右键翻页。"
            ),
            Class::Land => format!(
                "使用游戏自身的载具生成功能，在你前方生成 {label}（{model}）。按左右键翻页。"
            ),
        });
        let mut item = Item::new(id, label, help, Kind::Action);
        if MOVED_IN_V0_4_8.contains(&model.as_str()) {
            // Moved to the Boats or Aircraft tab in v0.4.8: orange, needs testing in game.
            item = item.new_test();
        }
        if RELABELED_IN_V0_5_2.contains(&model.as_str()) {
            // Renamed in v0.5.2 (the name table's text belonged to another vehicle): green and orange.
            item = item.new_ok().new_test();
        }
        items.push(item);
        seen.push(model);
    };
    for model in extra {
        add(model, None);
    }
    for (shown, model) in VEHICLES {
        add(model, Some(shown));
    }
    items
}

/// The 14 models moved out of the Vehicles tab in v0.4.8 (see [`crate::classes`]), starred orange there.
const MOVED_IN_V0_4_8: [&str; 14] = [
    "216cstreamer",
    "blade500",
    "clarion",
    "crake",
    "cretacean",
    "dzy200",
    "dzy80",
    "flatdeck",
    "fortune",
    "hemming",
    "nepa",
    "rhode",
    "tao",
    "torlan",
];

/// The 13 models whose shown name was corrected in v0.5.2 (ScriptHook VI's name table had another vehicle's standout
/// name, a description or a wrong maker for them; gta6master's catalog, joined by model key, has the right name),
/// starred green and orange.
const RELABELED_IN_V0_5_2: [&str; 13] = [
    "alvinov1",
    "ambulance2",
    "cypher",
    "dorado",
    "dubsta",
    "guardiantx2",
    "intruder",
    "nepa",
    "phantom3",
    "shuttle",
    "slamvan",
    "willard",
    "yosemite1500",
];

/// The spawn rows split by tab: the Vehicles tab's and the Motorbikes tab's, each under its group headers
/// ([`Group`], the game's own classes; models with no known class first, under "Your list"), then boats and aircraft.
struct Split {
    vehicles: Vec<Item>,
    motorbikes: Vec<Item>,
    boats: Vec<Item>,
    aircraft: Vec<Item>,
}

fn by_class(items: Vec<Item>) -> Split {
    let (mut boats, mut aircraft, mut yours) = (Vec::new(), Vec::new(), Vec::new());
    let mut groups: Vec<(Group, Vec<Item>)> = Group::ALL.iter().map(|&g| (g, Vec::new())).collect();
    for item in items {
        let model = &item.id[MODEL_PREFIX.len()..];
        match (class_of(model), group_of(model)) {
            (Class::Boat, _) => boats.push(item),
            (Class::Aircraft { .. }, _) => aircraft.push(item),
            (Class::Land, Some(g)) => groups
                .iter_mut()
                .find(|(h, _)| *h == g)
                .expect("every group is listed")
                .1
                .push(item),
            (Class::Land, None) => yours.push(item),
        }
    }
    let (mut vehicles, mut motorbikes) = (Vec::new(), Vec::new());
    if !yours.is_empty() {
        vehicles.push(Item::header("hdr.cars.yours", "你的列表").hide_when_searching());
        vehicles.extend(yours);
    }
    for (g, rows) in groups {
        if rows.is_empty() {
            continue;
        }
        if g.motorbike() {
            // Moved to their own tab in v0.5.1: green and orange.
            motorbikes.push(Item::header(g.id(), g.label()).hide_when_searching());
            motorbikes.extend(rows.into_iter().map(|i| i.new_ok().new_test()));
        } else {
            vehicles.push(Item::header(g.id(), g.label()).hide_when_searching());
            vehicles.extend(rows);
        }
    }
    Split {
        vehicles,
        motorbikes,
        boats,
        aircraft,
    }
}

fn character_items() -> Vec<Item> {
    let mut items = vec![
        action(
            "swap.lead",
            "切换杰森 / 露西亚",
            "切换到游戏保留的另一位主角搭档（当前为露西亚时切换到杰森，当前为杰森时切换到露西亚）。仅限步行时使用；切换过程中或画面淡出时不可用。采用 worldsmithh 的 worldsmith 方式（CHANGE_PLAYER_TO_PED）。",
        )
        .new_ok()
        .new_test(),
        action(
            "swap.nearest",
            "扮演最近的人",
            "控制 10 米内最近的存活人物（剧情角色除外）。仅限步行时使用。选择“自己”即可返回。",
        )
        .new_ok()
        .new_test(),
        action(
            "ped.yourself",
            "自己",
            "返回首次切换前使用的角色。GHST 为供你控制而生成的人物会被移除。",
        )
        .new_ok()
        .new_test(),
    ];
    let mut seen =
        std::collections::HashSet::from([peds::JASON, peds::LUCIA, peds::MANDY, peds::VICKI]);
    for (name, hash) in PINNED {
        let id = leak(format!("ped.{hash:016x}"));
        let help = leak(format!(
            "扮演 {name}：在你身旁生成一个 {name} 并由你控制。仅限步行时使用。选择“自己”即可返回。",
            name = crate::locale::translate(name)
        ));
        items.push(Item::new(id, name, help, Kind::Action).new_ok().new_test());
    }
    for ped in PEDS.iter().copied() {
        if !seen.insert(ped.hash) {
            continue;
        }
        let id = leak(format!("ped.{:016x}", ped.hash));
        let help = leak(format!(
            "{}（{}）：在你身旁生成该模型的人物并由你控制。仅限步行时使用。选择“自己”即可返回。输入文字可筛选列表。",
            crate::locale::translate(ped.name), ped.model
        ));
        items.push(
            Item::new(id, ped.name, help, Kind::Action)
                .new_ok()
                .new_test(),
        );
    }
    items
}

/// A Character row's model hash (`ped.` plus 16 hex digits), or `None` for Yourself or another row.
pub fn ped_hash(id: &str) -> Option<u64> {
    id.strip_prefix("ped.")
        .filter(|h| h.len() == 16 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .and_then(|h| u64::from_str_radix(h, 16).ok())
}

fn weapon_items() -> Vec<Item> {
    let mut items = vec![
        // v0.5.5: moved from Player (acedeeno picked them as weapon rows). Same ids, so the game side is unchanged.
        toggle("more.explosive", "爆炸子弹", "射中的目标会爆炸。")
            .pinned()
            .new_ok()
            .new_test(),
        toggle("more.one_shot", "一击必杀", "被你射中的人物会立即倒下。")
            .pinned()
            .new_ok()
            .new_test(),
        action(
            "weapons.full_mod",
            "完全改装手中武器",
            "为手中枪械的每个配件槽随机选用有效配件，并随机选择外观，每次按下可获得不同组合。目前对照过的菜单均未展示在本作游戏内成功安装武器配件（VINCO 的 Weapon Workshop 将其称为 Lab），因此此功能暂不修改任何内容：按下时只记录日志并提示。未经测试，可能无效。",
        )
        .new_test(),
        Item::new(
            "weapons.pickup",
            "给予方式",
            "放入背包：武器直接放入物品栏。放在地上：武器作为拾取物落在脚边，走过去即可拾取。此设置不保存到 ghst-trainer.ini，每次启动游戏都会恢复默认值。按左、右或 Enter 键切换。",
            Kind::Choice(&GIVE_TO),
        )
        .pinned(),
        action(
            "weapons.loadout",
            "给予整套装备",
            "给予 ghst-trainer.ini 中设置的武器组合（或默认的手枪、步枪、霰弹枪和冲锋枪），并附带弹药；若“给予方式”设为“放在地上”，则生成拾取物。",
        )
        .pinned(),
    ];
    for (id, label, _) in WEAPON_SETS {
        items.push(
            action(
                id,
                leak(crate::locale::translate(label)),
                "给予游戏自身的作弊武器组合（采用 ViceMenu 的方式）。",
            )
            .pinned()
            .new_test(),
        );
    }
    let mut last = "";
    for w in WEAPONS {
        if w.group != last {
            last = w.group;
            items.push(Item::header(
                leak(format!(
                    "hdr.weapon.{group}",
                    group = w.group.to_ascii_lowercase().replace(' ', "_")
                )),
                w.group,
            ));
        }
        let id = leak(format!("{WEAPON_PREFIX}{:08x}", w.hash));
        let help = leak(format!(
            "{}：获得此武器及 250 发弹药。按左右键翻页。",
            crate::locale::translate(w.group)
        ));
        items.push(Item::new(id, w.name, help, Kind::Action));
    }
    items
}

fn current_vehicle_items() -> Vec<Item> {
    vec![
        Item::new(
            "vehicles.spawn_mode",
            "生成模式",
            "前方：载具生成在你面前。车内：你会坐进驾驶座，引擎已启动，可直接驾驶（船只生成在附近水面，飞行器生成在地面；拖车和火车车厢始终生成在前方）。适用于所有生成列表（载具、摩托车、船只、飞行器）。此设置不保存到 ghst-trainer.ini，每次启动游戏都会恢复默认值。按左、右或 Enter 键切换。",
            Kind::Choice(&SPAWN_MODES),
        )
        .hide_when_searching()
        .new_ok()
        .new_test(),
        Item::header("hdr.vehicle.current", "当前载具").hide_when_searching(),
        action(
            "vehicle.flip",
            "翻正",
            "将载具翻正，使车轮重新着地。",
        )
        .hide_when_searching()
        .new_test(),
        action("vehicle.boost", "加速", "使载具向前猛冲。")
            .hide_when_searching()
            .new_test(),
        toggle(
            "vehicle.god",
            "载具无敌",
            "你所在的载具不会受到伤害。",
        )
        .hide_when_searching(),
        toggle(
            "vehicle.engine",
            "引擎",
            "启动或关闭引擎；关闭后引擎会保持熄火。",
        )
        .hide_when_searching(),
        toggle(
            "vehicle.power",
            "增强动力",
            "将最高速度和牵引力提升至 1.5 倍。",
        )
        .hide_when_searching(),
        page(
            "go.vehicle_more",
            "更多载具选项",
            "氮气、重装碾压、车门、车灯、轮胎、改装等更多选项。",
            VEHICLE_MORE,
        )
        .hide_when_searching()
        .new_test(),
        Item::header("hdr.vehicle.spawn", "生成"),
    ]
}

const fn toggle(id: Id, label: &'static str, help: &'static str) -> Item {
    Item::new(id, label, help, Kind::Toggle)
}
const fn action(id: Id, label: &'static str, help: &'static str) -> Item {
    Item::new(id, label, help, Kind::Action)
}
const fn page(id: Id, label: &'static str, help: &'static str, to: usize) -> Item {
    Item::new(id, label, help, Kind::Submenu(to))
}

/// The pages; the first nine are the icon tabs.
pub fn pages() -> Vec<Page> {
    let mut pages = vec![
        Page {
            title: "",
            items: Vec::new(),
            searchable: false,
            tab: false
        };
        PAGES
    ];
    let mark_tab = |p: &mut Page, title: &'static str, items: Vec<Item>, searchable: bool| {
        p.title = title;
        p.items = items;
        p.searchable = searchable;
        p.tab = true;
    };
    mark_tab(
        &mut pages[PLAYER],
        "玩家",
        vec![
            toggle("player.god", "无敌模式", "你不会受到任何伤害。").new_ok().new_test(),
            toggle("player.never_wanted", "永不被通缉", "警察永远不会追捕你。").new_test(),
            action(
                "player.heat_clear",
                "清除通缉等级与热度",
                "甩掉警察并清除追查热度：清除当前警情、警方对你和载具的记录以及报案信息（采用 worldsmithh 的 worldsmith 方式）。",
            )
            .new_ok()
            .new_test(),
            action("player.heal", "治疗", "恢复全部生命和身体状态（使用游戏原生函数；若未回满则使用恢复生命作弊功能）。").new_test(),
            toggle("player.ammo", "无限弹药", "无需换弹，弹药永不耗尽。").new_test(),
            page("go.money", "金钱（在线/高风险）", "立即增加预设金额；总额超过 $20,000 时先提高钱包上限。默认启用，除非在 ghst-trainer.ini 的 [risky] 下设置 money = no。", MONEY).new_test(),
            toggle("player.stamina", "无限耐力", "冲刺和游泳不会疲劳。"),
            toggle("player.fast_run", "快速奔跑", "将冲刺速度提升至 1.5 倍。").new_test(),
            toggle("player.proof_bullet", "防弹", "免疫枪弹伤害。"),
            toggle("player.proof_fire", "防火", "免疫火焰伤害。"),
            toggle("player.proof_explosion", "防爆", "免疫爆炸伤害。"),
            toggle("player.proof_fall", "免疫坠落伤害", "免疫坠落伤害。"),
            toggle("player.no_ragdoll", "禁用布娃娃", "受到撞击时仍保持站立。").new_test(),
            page("go.character", "角色", "扮演游戏中的任意人物。输入文字可筛选列表。", CHARACTER),
            Item::new(
                "player.relationship",
                "关系状态",
                "固定杰森与露西亚的关系等级（1-4），或交由剧情决定。",
                Kind::Choice(&RELATIONSHIP_LABELS),
            ),
            Item::new(
                "player.criminal",
                "犯罪状态",
                "固定杰森与露西亚的犯罪档案等级（1-4），或交由剧情决定。",
                Kind::Choice(&CRIMINAL_LABELS),
            ),
            Item::new(
                "player.wanted",
                "通缉等级",
                "设置通缉等级（0-6 星），立即生效。",
                Kind::Number { min: 0.0, max: 6.0, step: 1.0, decimals: 0, suffix: "" },
            )
            .new_test(),
            Item::header("hdr.player.more", "更多（v0.4.0）"),
            toggle("more.invisible", "隐身", "任何人都看不到你。").new_ok(),
            toggle("more.police_ignore", "警察无视你", "警察会无视你。").new_test(),
            toggle("more.everyone_ignore", "所有人无视你", "任何人都不会对你作出反应。").new_ok(),
            toggle("more.super_jump", "超级跳", "跳得更高、更远。").new_ok(),
            toggle("more.noclip", "穿墙飞行", "自由飞行并穿过一切：W/S 沿视线前后移动，Space/Ctrl 上下移动，Shift 加速。").new_ok(),
            toggle("more.freeze", "原地冻结", "将你固定在原地。").new_ok(),
            toggle("more.breath", "长时间闭气", "大幅延长水下屏息时间。").new_ok(),
            action("more.armour", "补满生命与护甲", "将所有身体状态（生命、体力、护甲）恢复至最大值。").new_ok(),
            toggle("player.regen", "生命恢复", "开启后，受伤时每半秒自动恢复最大生命值的 5%。使用游戏自身的生命原生函数。").new_test(),
            page("go.attributes", "属性", "露西亚和杰森的属性等级（采用 gta6master 的方式）。", ATTRIBUTES).new_test(),
        ],
        false,
    );
    pages[CHARACTER] = Page {
        title: "角色",
        items: character_items(),
        searchable: true,
        tab: true,
    };
    pages[WEAPONS_PAGE] = Page {
        title: "武器",
        items: weapon_items(),
        searchable: true,
        tab: true,
    };
    let extra = EXTRA_MODELS
        .get()
        .map(|v| v.iter().map(String::as_str).collect::<Vec<_>>())
        .unwrap_or_default();
    let split = by_class(vehicle_items(extra.into_iter()));
    let mut vehicles = current_vehicle_items();
    vehicles.extend(split.vehicles);
    pages[VEHICLES_PAGE] = Page {
        title: "载具",
        items: vehicles,
        searchable: true,
        tab: true,
    };
    pages[MOTORBIKES_PAGE] = Page {
        title: "摩托车",
        items: split.motorbikes,
        searchable: true,
        tab: true,
    };
    pages[BOATS_PAGE] = Page {
        title: "船只",
        items: split.boats,
        searchable: true,
        tab: true,
    };
    pages[AIRCRAFT_PAGE] = Page {
        title: "飞机",
        items: split.aircraft,
        searchable: true,
        tab: true,
    };
    pages[TELEPORT] = Page {
        title: "传送",
        items: vec![
            action(
                "world.waypoint",
                "传送到航点",
                "传送到地图标记点。v0.5.4：驾驶汽车、自行车、摩托车或卡车时会连同载具一起传送（Larp 同样适用）；船只会放到标记点的开阔水域，若没有合适水域则拒绝传送。乘客状态、飞行器内或火车内不可用。改编自 kk-nice 的拉取请求 #18。",
            )
            .new_test(),
            action(
                "teleport.vehicle_waypoint",
                "将载具传送到航点",
                "驾驶陆地载具（汽车、自行车、摩托车、卡车；船只、飞行器和火车除外）时，将你和载具一起传送到地图标记点附近最近的道路节点，朝向道路、停在地面且速度为 0。若未设标记点、未驾驶陆地载具或找不到道路，会显示提示并保持原位。日志行以 tpveh: 开头。",
            )
            .new_ok()
            .new_test(),
            action("teleport.save", "保存位置", "记住当前位置。"),
            action(
                "teleport.load",
                "已保存位置",
                "返回已保存的位置。",
            ),
            action(
                "teleport.undo",
                "撤销传送",
                "返回上次传送前的位置（适用于传送页的任意操作）。再次按下可回到撤销前的位置。只移动人物，不移动载具。",
            )
            .new_test(),
            action("teleport.forward", "前进 10 米", "向前短距离传送。"),
            action(
                "more.tp_fwd50",
                "前进 50 米",
                "向前长距离传送（载具也会一起移动）。",
            )
            .new_ok(),
            action("more.tp_up", "上升 10 米", "垂直向上传送。").new_ok(),
            action("more.tp_down", "下降 10 米", "垂直向下传送。").new_ok(),
            action(
                "more.tp_other",
                "前往另一位主角",
                "传送到另一位主角杰森或露西亚身旁。",
            )
            .new_ok(),
            action(
                "more.bring_other",
                "召回另一位主角",
                "将另一位主角带到你身旁。",
            )
            .new_ok(),
            action(
                "more.tp_save2",
                "保存位置 2",
                "将当前位置保存到位置槽 2。",
            )
            .new_ok(),
            action("more.tp_load2", "位置 2", "返回位置槽 2 保存的地点。").new_ok(),
            action(
                "more.tp_save3",
                "保存位置 3",
                "将当前位置保存到位置槽 3。",
            )
            .new_ok(),
            action("more.tp_load3", "位置 3", "返回位置槽 3 保存的地点。").new_ok(),
        ],
        searchable: false,
        tab: true,
    };
    let mut world = Vec::new();
    // v0.5.5: Clear area first (acedeeno's most-used row on this page).
    world.push(action(
        "world.clear_area",
        "清除区域",
        "移除周围的车辆和人物。",
    ));
    // v0.5.5 (acedeeno): traffic and pedestrians, each on/off with its own level, right after Clear area. Not kept in
    // the ini: every start both are on at Medium, the game's own density, and nothing is overridden until a row changes.
    world.extend([
        toggle(
            "more.traffic_on",
            "交通",
            "开启：按“交通密度”正常生成车流。关闭：完全不生成车流。每次启动时默认开启（不保存到 ini）。",
        )
        .new_test(),
        Item::new(
            "more.traffic_level",
            "交通密度",
            "交通开启时的车流密度：低（0.3 倍）、中（1 倍，游戏默认）或高（2 倍）。每次启动时默认为中（不保存到 ini）。",
            Kind::Choice(&LEVEL_LABELS),
        )
        .new_test(),
        toggle(
            "more.peds_on",
            "行人",
            "开启：按“行人密度”正常生成行人。关闭：完全不生成随机行人。每次启动时默认开启（不保存到 ini）。",
        )
        .new_test(),
        Item::new(
            "more.peds_level",
            "行人密度",
            "行人开启时的人群密度：低（0.3 倍）、中（1 倍，游戏默认）或高（2 倍）。每次启动时默认为中（不保存到 ini）。",
            Kind::Choice(&LEVEL_LABELS),
        )
        .new_test(),
    ]);
    for (id, label, hour) in TIMES {
        world.push(action(
            id,
            leak(crate::locale::translate(label)),
            leak(format!("将时间设为 {hour}:00。")),
        ));
    }
    world.extend([
        toggle("time.paused", "冻结时间", "让游戏时钟停止。"),
        page("go.weather", "天气", "选择天气。", WEATHER),
        toggle("world.slow", "慢动作", "一切以 0.3 倍速度运行。").new_test(),
        action("world.skip_mission", "跳过任务", "通过并跳过当前剧情任务。需要开启“允许任务脚本补丁”。").new_test(),
        toggle("world.skip_checkpoint", "失败时跳过检查点", "始终在任务失败界面显示“跳过检查点”。需要开启“允许任务脚本补丁”；会等待任务开始。")
            .new_test(),
        action("world.skip_cutscene", "跳过过场动画", "跳过当前过场动画（允许任务脚本补丁时可强制跳过）。").new_test(),
        toggle(
            "world.mission_patches",
            "允许任务脚本补丁",
            "“跳过任务”和“失败时跳过检查点”所需的开关，也允许强制跳过过场动画。与设置页的开关相同；默认关闭。",
        )
        .new_test(),
        page("go.time", "时间", "设置任意小时、前进或后退一小时，或与电脑时钟同步。", TIME),
        action("world.inspect", "检查", "将修改器读取到的你和世界的信息写入 ghst-trainer.log。"),
        action("world.companion", "生成伴侣", "在你前方生成一个面向你的人物。"),
        action("world.prop", "生成道具", "在你前方的地面生成一个道具。"),
        action("world.look", "查看注视目标", "查看你正前方的目标。"),
        action("more.sunrise", "日出", "将时间设为 6:00。").new_ok(),
        toggle("more.no_cops", "禁用随机警察", "不生成巡逻警车。").new_ok(),
        toggle("more.no_trains", "禁用随机火车", "不生成火车。").new_ok(),
        toggle("more.no_boats", "禁用随机船只", "不生成船只。").new_ok(),
        toggle("more.peds_flee", "行人逃跑", "所有人都会逃离你。").new_ok(),
        Item::new("more.gravity", "重力", "降低所有物体受到的重力。", Kind::Choice(&GRAVITY_LABELS)).new_test(),
        Item::new("more.rain", "降雨", "设置降雨强度。", Kind::Number { min: 0.0, max: 1.0, step: 0.25, decimals: 2, suffix: "" }).new_ok(),
        Item::new("more.wind", "风速", "设置风速。", Kind::Number { min: 0.0, max: 12.0, step: 1.0, decimals: 0, suffix: " m/s" }).new_ok(),
        action("more.clear_effects", "清除屏幕效果", "移除屏幕滤镜。").new_ok(),
        action("more.stop_shake", "停止镜头抖动", "使镜头停止抖动。").new_ok(),
        action("more.next_radio", "下一首广播", "跳过当前歌曲。").new_ok(),
        page("go.info", "信息", "位置、速度、生命、通缉等级与帧率。", INFO).new_ok(),
    ]);
    pages[WORLD] = Page {
        title: "世界",
        items: world,
        searchable: false,
        tab: true,
    };
    pages[WEATHER] = Page {
        title: "天气",
        items: vec![
            Item::new(
                "weather.type",
                "天气",
                "选择天气；天气会保持不变，直到选择“自然天气”。",
                Kind::Choice(&WEATHER_LABELS),
            ),
            action(
                "weather.natural",
                "自然天气",
                "恢复游戏自身的天气循环。",
            ),
            toggle(
                "weather.freeze",
                "冻结天气",
                "使天气保持不变。",
            ),
        ],
        searchable: false,
        tab: false,
    };
    pages[TIME] = Page {
        title: "时间",
        items: vec![
            Item::new(
                "time.hour",
                "小时",
                "设置游戏时间。游戏仍在加载时不可用。",
                Kind::Number {
                    min: 0.0,
                    max: 23.0,
                    step: 1.0,
                    decimals: 0,
                    suffix: ":00",
                },
            ),
            action("time.forward", "时间前进一小时", "时间前进一小时。"),
            action("time.back", "时间后退一小时", "时间后退一小时。"),
            toggle(
                "time.system",
                "与系统时间同步",
                "使游戏时间与电脑时钟同步。",
            ),
        ],
        searchable: false,
        tab: false,
    };
    pages[SETTINGS] = Page {
        title: "设置",
        items: vec![
            Item::new(
                "menu.scale",
                "菜单大小",
                "按画面高度调整菜单大小。",
                Kind::Number {
                    min: 0.6,
                    max: 1.6,
                    step: 0.05,
                    decimals: 2,
                    suffix: "x",
                },
            ),
            Item::new(
                "menu.side",
                "菜单位置",
                "选择菜单位于画面的哪一侧（默认右上角）。",
                Kind::Choice(&SIDE_LABELS),
            ),
            Item::new(
                "menu.opacity",
                "面板透明度",
                "设置玻璃面板的不透明度。90% 可保证明亮场景中的文字清晰可读。",
                Kind::Number {
                    min: 80.0,
                    max: 100.0,
                    step: 5.0,
                    decimals: 0,
                    suffix: "%",
                },
            ),
            Item::new(
                "menu.motion",
                "动画",
                "完整：播放全部动画；降低：仅保留选中项底板动画；关闭：立即切换。",
                Kind::Choice(&MOTION_LABELS),
            ),
            toggle(
                "settings.mission_patches",
                "允许任务脚本补丁",
                "默认关闭。“跳过任务”和“失败时跳过检查点”会修改剧情脚本字节，可能与其他模组冲突。",
            ),
            toggle(
                "settings.previews",
                "预览",
                "默认开启。选中载具或武器时，菜单下方的图片框会显示预览。图片为 DLL 旁 ghst-previews\\vehicles\\<model> 和 ghst-previews\\weapons\\<name> 中的 PNG 或 JPG 文件。图片包是发布页的可选独立下载（ghst-previews.zip）：解压到 mods 文件夹，形成 mods\\ghst-previews\\... 路径。图片框不会生成任何实体（下方的“幽灵预览”才是游戏世界中的副本）。",
            )
            .new_ok()
            .new_test(),
            toggle(
                "settings.ghost",
                "幽灵预览",
                "默认开启。浏览生成列表（载具、摩托车、船只、飞行器）时，会在你前方显示当前选中载具的半透明静止副本：无碰撞、不会受损、不会旋转，同时只显示一个。离开列表、关闭菜单、进入载具、死亡、读档或生成真实载具时，副本会消失。副本直接创建，不使用游戏的载具作弊功能，因此不会移除你上次生成的载具。火车不显示副本。此设置不保存到 ghst-trainer.ini，每次启动游戏都会恢复默认值。",
            )
            .new_ok()
            .new_test(),
            action(
                "settings.badges",
                "标记说明",
                "绿色 = 新增且已检查。橙色 = 新增或已更改：需要在游戏中测试。红色 = 已损坏。灰色 = 待处理（等待条件满足）。标记可以组合显示。",
            )
            .new_test(),
            action("settings.about", "关于", "关于此菜单。"),
        ],
        searchable: false,
        tab: true,
    };
    pages[VEHICLE_MORE] = Page {
        title: "更多载具选项",
        items: vec![
        action("more.veh_fix_tyres", "修复轮胎", "修复所有爆胎。").new_test(),
        toggle("more.veh_tyres", "防爆轮胎", "轮胎永远不会爆裂。").new_ok(),
        toggle(
            "more.veh_autorepair",
            "自动维修",
            "每次启动游戏时开启（在此关闭后会保持关闭，以 auto_repair 保存到 ghst-trainer.ini）。使当前载具保持完好且无法损坏：受损时自动修复（最多每秒一次）、载具无敌、轮胎不会爆裂。人物无敌模式独立控制，初始为关闭。",
        )
        .new_ok()
        .new_test(),
        toggle("more.veh_invisible", "载具隐身", "任何人都看不到你所在的载具。").new_ok(),
        toggle("more.veh_seatbelt", "安全带", "不会从自行车或摩托车上摔落，也不会撞破挡风玻璃飞出。").new_ok(),
        action("more.veh_doors_open", "打开车门", "打开所有车门。").new_ok(),
        action("more.veh_doors_shut", "关闭车门", "关闭所有车门。").new_ok(),
        action("more.veh_lock", "锁定车门", "锁定载具。").new_ok(),
        action("more.veh_unlock", "解锁车门", "解锁载具。").new_ok(),
        toggle("more.veh_spawn_clean", "生成干净载具", "默认开启。修改器生成的汽车会标记为非赃车、归你所有、已解锁，并移除追踪器部件，目的是让 Paint & Spray 能登记它（尚未在游戏中确认）。请测试：日志会报告读取结果，行首为 spawnclean:。").new_ok().new_test(),
        action("more.veh_remove_tracker", "移除追踪器", "移除当前载具的追踪器部件，并将其标记为非赃车且归你所有。请测试：检查追踪器图标是否消失。").new_ok().new_test(),
        action("more.veh_register", "登记载具", "将当前载具登记为你的：标记为非赃车、归你所有、已解锁、追踪器已移除，并设置游戏的所有权装饰标记（采用 worldsmithh 的 worldsmith 方式）。自 v0.5.5 起，还会关联你已拥有的同型号车辆车库记录（“我的车辆”使用的关联），因为此前仅设置标记仍会使改装店提示未登记。如果你没有该型号的车辆，就没有可关联的记录。未经测试，可能无效。日志行以 register: 开头。").new_ok().new_test(),
        Item::new("more.veh_lights", "车灯", "前灯模式：正常、始终开启或关闭（关闭使用前作的数值，需要测试）。", Kind::Choice(&LIGHT_LABELS)).new_test(),
        action("more.veh_windows_down", "降下车窗", "降下所有车窗。").new_test(),
        action("more.veh_windows_up", "升起车窗", "升起所有车窗。").new_test(),
        action("more.veh_jump", "载具跳跃", "使载具向上、向前跃起。").new_ok(),
        action("more.veh_stop", "立即停车", "使载具立即停止。").new_ok(),
        Item::new("more.veh_power", "动力倍率", "使用游戏的动力作弊增益提升当前载具动力（1 倍为原厂）。", Kind::Number { min: 1.0, max: 50.0, step: 1.0, decimals: 0, suffix: "x" }).new_test(),
        Item::new("more.veh_speed_limit", "最高速度限制", "限制载具的最高速度；0 表示不限速。", Kind::Number { min: 0.0, max: 100.0, step: 5.0, decimals: 0, suffix: " m/s" }).new_test(),
        Item::new("more.veh_dirt", "脏污程度", "载具的脏污程度（0 为干净，15 为极脏）。", Kind::Number { min: 0.0, max: 15.0, step: 1.0, decimals: 0, suffix: "" }).new_ok(),
        action("more.veh_enter_nearest", "进入最近载具", "坐进 50 米内最近载具的驾驶座。").new_ok(),
        action("more.veh_explode", "引爆载具", "引爆你所在的载具（请先下车）。").new_ok(),
        toggle("more.nos", "氮气", "开启后，在载具内按住氮气键（左 Shift；在 ghst-trainer.ini 中为 nos_key）即可加速。").new_test(),
        Item::new("more.nos_strength", "氮气强度", "设置氮气的推进力度。", Kind::Number { min: 1.0, max: 10.0, step: 1.0, decimals: 0, suffix: "" }).new_test(),
        toggle("more.juggernaut", "重装碾压", "驾驶时，你的载具不会受损，并会将遇到的车辆撞开（8 米范围内）。v0.4.6：推动前先唤醒车辆；日志会记录处理结果。").new_test(),
        Item::new("more.juggernaut_strength", "碾压力度", "设置撞开其他车辆的力度（重装碾压开启时生效）。", Kind::Number { min: 1.0, max: 10.0, step: 1.0, decimals: 0, suffix: "" }).new_test(),
        page("go.customize", "定制", "为当前载具设置氮气、性能、车漆、车窗色、霓虹灯、车轮和轮圈。", CUSTOMIZE).new_test(),
        Item::header("hdr.vehicle.mycars", "我的车辆"),
        action("garage.list", "列出我的车辆", "只读：将你拥有的车辆（型号、车库槽位、记录）及数量写入 ghst-trainer.log（行首为 garage:），并显示总数。不修改任何内容。参考 worldsmithh 的 worldsmith 读取车库的方式，为 GHST 重新编写。").new_ok().new_test(),
        action("garage.spawn_all", "在身边生成我的全部车辆", "将你拥有的所有汽车（最多 40 辆）按数量均匀排列在周围一圈，车头朝向中心：先加载各自模型，再每帧生成几辆。车辆直接创建（与幽灵预览相同），因此保留上次生成的汽车；随后关联其车库记录，以保留所有权和外观。若游戏拒绝关联，仍会生成相同型号。“清除生成的我的车辆”可移除它们。请先备份存档。").new_ok().new_test(),
        action("garage.clear", "清除生成的我的车辆", "移除“在身边生成我的全部车辆”生成且仍存在的汽车（你当前乘坐的除外）。不会改动车库列表。").new_ok().new_test(),
        Item::header("hdr.vehicle.fuel", "燃油与仪表"),
        action("fuel.refuel", "加油", "加满当前载具的油箱（使用游戏自身的燃油原生函数，采用 Kerosene 的方式）。").new_ok().new_test(),
        toggle("fuel.infinite", "无限燃油", "当前载具的燃油不会耗尽；离开载具后会恢复耗油，关闭此功能也会恢复耗油。").new_ok().new_test(),
        toggle("vehicle.speedo", "速度计", "开启后，在载具内且菜单关闭时，游戏右下角会显示小型速度面板（mph）。使用游戏自身的速度读数。").new_ok().new_test(),
        Item::header("hdr.vehicle.unlocks", "解锁"),
        action("unlock.all", "解锁全部车辆部件与武器", "在改装店和武器店解锁原本需要竞赛、挑战或剧情进度的车辆部件、武器及配件（采用 Octane 的方式：使用游戏自身的奖励流程）。不会完成你的挑战，也不会改动付费版本专属物品。仅在 Octane 的模拟器中测试过，尚未在游戏中测试：请先备份存档。读档后会重新锁定。").new_ok().new_test(),
        toggle("unlock.keep", "保持解锁", "开启后每 10 秒检查一次，重新解锁因读档而锁定的物品。关闭后停止检查；已解锁物品保持可用，直到再次读档。").new_ok().new_test(),
        ],
        searchable: false,
        tab: false,
    };
    pages[CUSTOMIZE] = Page {
        title: "定制",
        items: vec![
            toggle(
                "more.nitrous",
                "氮气系统",
                "为当前载具安装游戏的氮气部件，并在开启时保持充满（采用 gta6master 的方式）。",
            )
            .new_test(),
            Item::header("hdr.custom.performance", "性能"),
            action("custom.max_all", "性能全部最大化", "为当前载具安装最佳引擎（升级阶段 4）和变速箱（等级 3）部件。游戏只接受适配该车的部件，拒绝其他部件。部件标识来自 ViceHook，名称来自 Kerosene。").new_ok().new_test(),
            Item::new("custom.engine", "引擎", "按编号为当前载具选择引擎部件（许多部件属于特定车型套件，游戏会拒绝不适配的部件）。按左右键切换，立即安装。", Kind::Choice(&ENGINE_LABELS)).new_ok().new_test(),
            Item::new("custom.transmission", "变速箱", "为当前载具选择变速箱部件。", Kind::Choice(&TRANSMISSION_LABELS)).new_ok().new_test(),
            Item::new("custom.brakes", "刹车", "按编号为当前载具选择刹车部件（各部件的具体效果尚未测试）。", Kind::Choice(&BRAKE_LABELS)).new_ok().new_test(),
            Item::new("custom.suspension", "悬挂", "按编号为当前载具选择悬挂部件（各部件的具体效果尚未测试）。", Kind::Choice(&SUSPENSION_LABELS)).new_ok().new_test(),
            Item::header("hdr.custom.cosmetics", "外观"),
            Item::new("custom.primary", "主颜色", "为当前载具设置游戏的主车漆（预混色），替换现有车漆。", Kind::Choice(&PAINT_1_LABELS)).new_ok().new_test(),
            Item::new("custom.secondary", "次颜色", "设置游戏的次车漆（预混色）。", Kind::Choice(&PAINT_2_LABELS)).new_ok().new_test(),
            Item::new("custom.paint3", "第三颜色", "设置游戏的第三车漆（预混色，多数汽车用于饰件或条纹）。", Kind::Choice(&PAINT_3_LABELS)).new_ok().new_test(),
            Item::new("custom.tint", "车窗色", "选择游戏的车窗着色。", Kind::Choice(&TINT_LABELS)).new_ok().new_test(),
            Item::new("custom.neon_colour", "霓虹套件", "为当前载具安装此颜色的霓虹灯套件：本作的霓虹灯会同时点亮所有区域。ViceHook 测试中已在车辆部件列表看到该套件，但尚未通过图片确认发光效果。", Kind::Choice(&NEON_LABELS)).new_ok().new_test(),
            Item::new("custom.wheels", "轮毂样式", "选择游戏的车轮样式（无名称，按编号选择）。", Kind::Choice(&WHEEL_LABELS)).new_ok().new_test(),
            page("go.rims", "轮圈", "按商店名称列出游戏中的全部轮圈（475 种）。输入文字可筛选。", RIMS_PAGE).new_ok().new_test(),
            action("custom.random", "随机定制", "随机设置主车漆、次车漆、车窗色、车轮样式和轮圈。").new_ok().new_test(),
            action("custom.stock", "原厂状态", "移除本次游戏启动以来 GHST 为当前载具安装的部件。无法恢复在 GHST 之外改动的部件的原厂外观；游戏的移除原生函数会忽略某些部件，它们会保留。未经测试，可能无效。").new_test(),
            toggle("custom.neon_front", "前霓虹", NEON_ZONE_HELP).new_test(),
            toggle("custom.neon_sides", "侧面霓虹", NEON_ZONE_HELP).new_test(),
            toggle("custom.neon_rear", "后霓虹", NEON_ZONE_HELP).new_test(),
            action("custom.light_colour", "灯光颜色", "依次切换当前载具的前灯着色部件（Headlight Tint 槽位）。v0.4.2 的方式会使游戏崩溃，现已停用。每次按下会安装该车型套件中此类的下一个部件，并移除上次安装的部件（列表来自 Octane，MIT；槽位来自游戏，采用 Kerosene 的方式，MIT）。未经测试，可能无效：游戏会拒绝某些部件，日志会注明具体部件（custom: 行）。").new_test(),
            action("custom.livery", "涂装", "依次切换涂装和贴膜。每次按下会安装该车型套件中此类的下一个部件，并移除上次安装的部件（列表来自 Octane，MIT；槽位来自游戏，采用 Kerosene 的方式，MIT）。未经测试，可能无效：游戏会拒绝某些部件，日志会注明具体部件（custom: 行）。").new_test(),
            action("custom.body", "车身部件", "依次切换车身、造型、翼子板、后备厢和空气动力学部件。每次按下会安装该车型套件中此类的下一个部件，并移除上次安装的部件（列表来自 Octane，MIT；槽位来自游戏，采用 Kerosene 的方式，MIT）。未经测试，可能无效：游戏会拒绝某些部件，日志会注明具体部件（custom: 行）。").new_test(),
            action("custom.plates", "车牌", "依次切换车牌样式。每次按下会安装该车型套件中此类的下一个部件，并移除上次安装的部件（列表来自 Octane，MIT；槽位来自游戏，采用 Kerosene 的方式，MIT）。未经测试，可能无效：游戏会拒绝某些部件，日志会注明具体部件（custom: 行）。").new_test(),
            action("custom.horn", "喇叭", "依次切换该车型名称中含 horn 的部件。对照菜单均没有喇叭选项，游戏文件也没有命名为喇叭的槽位，因此这只是推测。未经测试，可能无效。").new_test(),
            action("custom.siren", "警报器", "依次切换警笛、警灯条和警笛声音部件；若该车型没有此类部件，会尝试 Kerosene 的四种警笛部件（MIT）。Kerosene 使用游戏内部添加流程安装它们，因为添加原生函数会拒绝非警用套件中的这些部件，因此可能无法安装。每次按下会安装该车型套件中此类的下一个部件，并移除上次安装的部件（列表来自 Octane，MIT；槽位来自游戏，采用 Kerosene 的方式，MIT）。未经测试，可能无效：游戏会拒绝某些部件，日志会注明具体部件（custom: 行）。").new_test(),
            action("custom.tires", "轮胎", "依次切换轮胎。每次按下会安装该车型套件中此类的下一个部件，并移除上次安装的部件（列表来自 Octane，MIT；槽位来自游戏，采用 Kerosene 的方式，MIT）。未经测试，可能无效：游戏会拒绝某些部件，日志会注明具体部件（custom: 行）。").new_test(),
            action("custom.spoiler", "扰流板", "依次切换扰流板。每次按下会安装该车型套件中此类的下一个部件，并移除上次安装的部件（列表来自 Octane，MIT；槽位来自游戏，采用 Kerosene 的方式，MIT）。未经测试，可能无效：游戏会拒绝某些部件，日志会注明具体部件（custom: 行）。").new_test(),
            action("custom.bumpers", "保险杠", "依次切换前后保险杠。每次按下会安装该车型套件中此类的下一个部件，并移除上次安装的部件（列表来自 Octane，MIT；槽位来自游戏，采用 Kerosene 的方式，MIT）。未经测试，可能无效：游戏会拒绝某些部件，日志会注明具体部件（custom: 行）。").new_test(),
            action("custom.hood", "引擎盖", "依次切换引擎盖。每次按下会安装该车型套件中此类的下一个部件，并移除上次安装的部件（列表来自 Octane，MIT；槽位来自游戏，采用 Kerosene 的方式，MIT）。未经测试，可能无效：游戏会拒绝某些部件，日志会注明具体部件（custom: 行）。").new_test(),
            action("custom.skirts", "侧裙", "依次切换侧裙。每次按下会安装该车型套件中此类的下一个部件，并移除上次安装的部件（列表来自 Octane，MIT；槽位来自游戏，采用 Kerosene 的方式，MIT）。未经测试，可能无效：游戏会拒绝某些部件，日志会注明具体部件（custom: 行）。").new_test(),
            action("custom.exhaust", "排气", "依次切换排气部件。每次按下会安装该车型套件中此类的下一个部件，并移除上次安装的部件（列表来自 Octane，MIT；槽位来自游戏，采用 Kerosene 的方式，MIT）。未经测试，可能无效：游戏会拒绝某些部件，日志会注明具体部件（custom: 行）。").new_test(),
            action("custom.roof", "车顶", "依次切换车顶。每次按下会安装该车型套件中此类的下一个部件，并移除上次安装的部件（列表来自 Octane，MIT；槽位来自游戏，采用 Kerosene 的方式，MIT）。未经测试，可能无效：游戏会拒绝某些部件，日志会注明具体部件（custom: 行）。").new_test(),
            action("custom.interior", "内饰", "依次切换内饰。每次按下会安装该车型套件中此类的下一个部件，并移除上次安装的部件（列表来自 Octane，MIT；槽位来自游戏，采用 Kerosene 的方式，MIT）。未经测试，可能无效：游戏会拒绝某些部件，日志会注明具体部件（custom: 行）。").new_test(),
            action("custom.seats", "座椅", "依次切换座椅。每次按下会安装该车型套件中此类的下一个部件，并移除上次安装的部件（列表来自 Octane，MIT；槽位来自游戏，采用 Kerosene 的方式，MIT）。未经测试，可能无效：游戏会拒绝某些部件，日志会注明具体部件（custom: 行）。").new_test(),
            action("custom.tail_tint", "尾灯颜色", "依次切换尾灯着色。每次按下会安装该车型套件中此类的下一个部件，并移除上次安装的部件（列表来自 Octane，MIT；槽位来自游戏，采用 Kerosene 的方式，MIT）。未经测试，可能无效：游戏会拒绝某些部件，日志会注明具体部件（custom: 行）。").new_test(),
            action("custom.pearlescent", "珠光漆", "依次切换珠光车漆。每次按下会安装该车型套件中此类的下一个部件，并移除上次安装的部件（列表来自 Octane，MIT；槽位来自游戏，采用 Kerosene 的方式，MIT）。未经测试，可能无效：游戏会拒绝某些部件，日志会注明具体部件（custom: 行）。").new_test(),
        ],
        searchable: false,
        tab: false,
    };
    pages[RIMS_PAGE] = Page {
        title: "轮圈",
        items: crate::parts_data::RIMS
            .iter()
            .map(|&(name, part)| {
                Item::new(
                    leak(format!("{RIM_PREFIX}{part:08X}")),
                    name,
                    "将这些轮圈安装到当前载具（使用游戏的添加原生函数）。输入文字可筛选。",
                    Kind::Action,
                )
                .new_ok()
                .new_test()
            })
            .collect(),
        searchable: true,
        tab: false,
    };
    pages[INFO] = Page {
        title: "信息",
        items: vec![
            action(
                "info.position",
                "位置",
                "在底栏和日志中显示当前位置。",
            )
            .new_ok(),
            action("info.speed", "速度", "显示你或当前载具的移动速度。").new_ok(),
            action("info.health", "生命", "显示当前生命值与最大生命值。").new_ok(),
            action(
                "info.wanted",
                "通缉等级",
                "显示当前通缉等级与最高等级。",
            )
            .new_ok(),
            action(
                "info.fps",
                "帧率",
                "显示修改器统计的游戏每秒更新次数。",
            )
            .new_ok(),
        ],
        searchable: false,
        tab: false,
    };
    let mut attributes = Vec::new();
    for (c, who) in ["Lucia", "Jason"].iter().enumerate() {
        let who = leak(crate::locale::translate(who));
        attributes.push(Item::header(leak(format!("hdr.attr.{c}")), who));
        for (a, name) in ATTRIBUTE_LABELS.iter().enumerate() {
            attributes.push(
                Item::new(
                    leak(format!("attr.{c}.{a}")),
                    leak(crate::locale::translate(name)),
                    leak(format!(
                        "{who} 的{}等级，范围 0-100（角色进度；立即生效）。",
                        crate::locale::translate(name)
                    )),
                    Kind::Number {
                        min: 0.0,
                        max: 100.0,
                        step: 5.0,
                        decimals: 0,
                        suffix: "",
                    },
                )
                .new_test(),
            );
        }
    }
    pages[ATTRIBUTES] = Page {
        title: "属性",
        items: attributes,
        searchable: false,
        tab: false,
    };
    pages[MONEY] = Page {
        title: "金钱",
        items: MONEY_PRESETS
            .iter()
            .map(|&(id, label, _)| {
                action(
                    id,
                    label,
                    "在线/高风险。通过游戏自身的物品栏奖励立即为剧情现金增加此金额（采用 gta6master 的方式）。请先备份存档。若新总额超过游戏的 $20,000 钱包上限，会先将上限提高至 $2,147,483,647；与 v0.4.9 的“取消钱包上限”使用相同的安全写入方式：仅在该项为 $20,000 或已提高的数值时写入。默认启用，除非在 ghst-trainer.ini 的 [risky] 下设置 money = no；仅限剧情模式；每一步均记录日志（money: 行）。",
                )
                .new_ok()
                .new_test()
            })
            .chain(std::iter::once(
                action(
                    "money.status",
                    "钱包与银行状态",
                    "显示随身现金（钱包）、藏匿现金、银行余额及总额，使用游戏自身的余额读取函数（KillianG 的 gta6-mod-sdk，MIT；先检查读取函数的字节）。只读：不会修改任何内容，因此无需设置 money = yes。",
                )
                .new_ok()
                .new_test(),
            ))
            .chain(std::iter::once(Item::header("hdr.money.buckme", "BuckMe 银行")))
            .chain(BUCKME_PRESETS.iter().map(|&(id, label, _)| {
                action(
                    id,
                    leak(crate::locale::translate(label)),
                    "请先备份存档。通过游戏自身的存款流程向你的 BuckMe 银行账户存入此金额（即游戏发放报酬时使用的交易，采用 Octane 和 Kerosene 的方式），绝不直接写入余额。超过账户上限的部分不会存入。仅限剧情模式；若在 ghst-trainer.ini 的 [risky] 下设置 money = no 则禁用；日志行以 bank: 开头。",
                )
                .new_ok()
                .new_test()
            }))
            .collect(),
        searchable: false,
        tab: false,
    };
    let _ = TABS;
    // v0.5.7: rows that likely can't work under SixM (6M) get the orange star and a note; none is disabled.
    crate::sixm::mark(&mut pages);
    pages
}

/// The backend: the menu's own settings, else the game actions.
pub struct Leonida {
    pub game: Box<dyn GameActions>,
}

impl Leonida {
    pub fn new(game: Box<dyn GameActions>) -> Leonida {
        Leonida { game }
    }
}

/// Rows the menu answers itself.
fn menus_own(id: Id) -> bool {
    id.starts_with("go.")
        || matches!(
            id,
            "menu.scale"
                | "menu.side"
                | "menu.opacity"
                | "menu.motion"
                | "settings.mission_patches"
                | "world.mission_patches"
                | "settings.previews"
                | "settings.ghost"
                | "vehicles.spawn_mode"
                | "settings.about"
                | "settings.badges"
        )
}

impl Backend for Leonida {
    fn value(&self, id: Id) -> Value {
        match id {
            "menu.scale" => Value::Number(f64::from(knobs::MENU_SCALE.get())),
            "menu.side" => {
                Value::Index(knobs::MENU_SIDE.load(std::sync::atomic::Ordering::Relaxed) as usize)
            }
            "menu.opacity" => Value::Number((f64::from(knobs::MENU_OPACITY.get()) * 100.0).round()),
            "menu.motion" => {
                Value::Index(knobs::MENU_MOTION.load(std::sync::atomic::Ordering::Relaxed) as usize)
            }
            "settings.mission_patches" | "world.mission_patches" => {
                Value::Bool(crate::config::mission_patches())
            }
            "weapons.pickup" => Value::Index(usize::from(crate::config::weapon_pickups())),
            "settings.previews" => {
                Value::Bool(knobs::PREVIEWS.load(std::sync::atomic::Ordering::Relaxed))
            }
            "settings.ghost" => Value::Bool(crate::config::ghost_preview()),
            "vehicles.spawn_mode" => Value::Index(usize::from(crate::config::spawn_inside())),
            id if menus_own(id) => Value::None,
            id => self.game.value(id),
        }
    }

    fn set(&mut self, id: Id, value: Value) -> Result<Option<String>, String> {
        let result = self.set_row(id, value);
        crate::sixm::note_apply(id, &result);
        result
    }

    fn available(&self, id: Id) -> Result<(), String> {
        if menus_own(id) {
            Ok(())
        } else {
            self.game.available(id)
        }
    }
}

impl Leonida {
    fn set_row(&mut self, id: Id, value: Value) -> Result<Option<String>, String> {
        match (id, value) {
            ("settings.previews", Value::Bool(on)) => {
                knobs::PREVIEWS.store(on, std::sync::atomic::Ordering::Relaxed);
                return Ok(Some(format!("预览已{}。", if on { "开启" } else { "关闭" })));
            }
            ("settings.ghost", Value::Bool(on)) => {
                crate::config::set_ghost_preview(on);
                knobs::log(&format!(
                    "ghost: Ghost preview {}",
                    if on { "on" } else { "off" }
                ));
                return Ok(Some(format!(
                    "幽灵预览已{}。",
                    if on { "开启" } else { "关闭" }
                )));
            }
            ("vehicles.spawn_mode", value) => {
                let inside = match value {
                    Value::Index(i) => i != 0,
                    Value::Bool(on) => on,
                    _ => !crate::config::spawn_inside(),
                };
                crate::config::set_spawn_inside(inside);
                knobs::log(&format!("spawnmode: {}", SPAWN_MODES[usize::from(inside)]));
                return Ok(Some(if inside {
                    "生成模式：内部。你会坐进驾驶座，引擎已启动。".to_owned()
                } else {
                    "生成模式：前方。载具会出现在你面前。".to_owned()
                }));
            }
            ("menu.scale", Value::Number(v)) => knobs::MENU_SCALE.set(v as f32),
            ("menu.side", Value::Index(i)) => {
                knobs::MENU_SIDE.store(u8::from(i != 0), std::sync::atomic::Ordering::Relaxed);
            }
            ("menu.opacity", Value::Number(v)) => {
                let v = (v / 100.0).clamp(0.80, 1.0) as f32;
                knobs::MENU_OPACITY.set(v);
            }
            ("menu.motion", Value::Index(i)) => {
                knobs::MENU_MOTION.store(i.min(2) as u8, std::sync::atomic::Ordering::Relaxed);
            }
            ("settings.mission_patches" | "world.mission_patches", Value::Bool(on)) => {
                crate::config::set_mission_patches(on);
                return Ok(Some(if on {
                    "任务脚本补丁已开启：“跳过任务”和“失败时跳过检查点”现在可以修改剧情脚本字节；可能与其他模组冲突。".to_owned()
                } else {
                    "任务脚本补丁已关闭：“跳过任务”和“失败时跳过检查点”再次变为灰色。".to_owned()
                }));
            }
            ("settings.badges", _) => {
                return Ok(Some("标记说明：绿色 = 新增且已检查，橙色 = 新增或已更改（需要在游戏中测试），红色 = 已损坏，灰色 = 待处理（等待条件满足）。标记可以组合显示。".into()));
            }
            ("settings.about", _) => {
                return Ok(Some(format!(
                    "GHST Trainer {}：适用于 VIctory-NVIDIA 的 VIper 修改器菜单。F4 打开或关闭；方向键或数字小键盘移动，Enter 或 5 选择，Backspace 或 0 返回。仅限单人模式。GPL-3.0-or-later。",
                    env!("CARGO_PKG_VERSION")
                )));
            }
            ("weapons.pickup", value) => {
                let on = match value {
                    crate::model::Value::Index(i) => i != 0,
                    crate::model::Value::Bool(on) => on,
                    _ => false,
                };
                return self
                    .game
                    .apply("weapons.pickup", crate::model::Value::Bool(on));
            }
            (id, value) if !menus_own(id) => return self.game.apply(id, value),
            _ => {}
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_traffic_and_pedestrian_rows_follow_clear_area_with_orange_stars() {
        use crate::model::Badge;
        let p = pages();
        let ids: Vec<&str> = p[WORLD].items.iter().map(|i| i.id).collect();
        assert_eq!(
            &ids[..5],
            [
                "world.clear_area",
                "more.traffic_on",
                "more.traffic_level",
                "more.peds_on",
                "more.peds_level"
            ]
        );
        for id in &ids[1..5] {
            let item = p[WORLD].items.iter().find(|i| i.id == *id).unwrap();
            assert!(item.badge.has(Badge::TEST), "{id} has the orange star");
        }
        for id in [
            "more.population",
            "more.traffic",
            "more.peds",
            "more.no_npcs",
        ] {
            assert!(!ids.contains(&id), "{id} was replaced");
        }
        for id in ["more.no_cops", "more.no_trains", "more.no_boats"] {
            assert!(ids.contains(&id), "{id} stays");
        }
        assert_eq!(LEVEL_LABELS, ["Low", "Medium", "High"]);
    }

    #[test]
    fn the_clean_car_rows_are_on_the_vehicle_page_with_both_stars() {
        use crate::model::Badge;
        let p = pages();
        for (id, label, kind) in [
            ("more.veh_spawn_clean", "生成干净载具", Kind::Toggle),
            ("more.veh_remove_tracker", "移除追踪器", Kind::Action),
            ("more.veh_register", "登记载具", Kind::Action),
        ] {
            let item = p[VEHICLE_MORE].items.iter().find(|i| i.id == id).unwrap();
            assert_eq!(item.label, label);
            assert_eq!(item.kind, kind);
            assert!(
                item.badge.has(Badge::NEW) && item.badge.has(Badge::TEST),
                "{id}"
            );
        }
    }

    #[test]
    fn the_neon_zones_are_enabled_with_orange_stars_and_the_neon_kit_is_orange() {
        use crate::model::Badge;
        let p = pages();
        let find = |id: &str| {
            p.iter()
                .flat_map(|p| p.items.iter())
                .find(|i| i.id == id)
                .unwrap()
        };
        for (id, label) in [
            ("custom.neon_front", "前霓虹"),
            ("custom.neon_sides", "侧面霓虹"),
            ("custom.neon_rear", "后霓虹"),
        ] {
            let item = find(id);
            assert_eq!(item.label, label);
            assert!(
                item.badge.has(Badge::TEST) && !item.badge.has(Badge::PENDING),
                "{id}"
            );
        }
        let kit = find("custom.neon_colour");
        assert_eq!(kit.label, "霓虹套件");
        assert!(
            kit.badge.has(Badge::NEW)
                && kit.badge.has(Badge::TEST)
                && !kit.badge.has(Badge::PENDING)
        );
        let light = find("custom.light_colour");
        assert!(
            light.badge.has(Badge::TEST)
                && !light.badge.has(Badge::PENDING)
                && !light.badge.has(Badge::BROKEN)
        );
        let ids: Vec<_> = p
            .iter()
            .flat_map(|p| p.items.iter())
            .map(|i| i.id)
            .collect();
        assert!(!ids.contains(&"more.neon") && !ids.contains(&"more.light_colour"));
    }

    #[test]
    fn god_mode_is_the_new_name_of_invincibility_and_set_cash_has_both_stars() {
        use crate::model::Badge;
        let p = pages();
        let find = |id: &str| {
            p.iter()
                .flat_map(|p| p.items.iter())
                .find(|i| i.id == id)
                .unwrap()
        };
        let god = find("player.god");
        assert_eq!(god.label, "无敌模式");
        assert!(god.badge.has(Badge::TEST));
        for (id, label, _) in MONEY_PRESETS {
            let row = find(id);
            assert_eq!(row.label, label);
            assert!(row.badge.has(Badge::NEW) && row.badge.has(Badge::TEST));
        }
        for gone in ["money.amount", "money.give", "money.set", "money.no_limit"] {
            assert!(
                !p.iter().flat_map(|p| p.items.iter()).any(|i| i.id == gone),
                "{gone} was removed from the Money page in v0.5.0"
            );
        }
        assert!(find("settings.badges").help.contains("灰色 = 待处理"));
    }
    use crate::actions::NotYet;
    use crate::model::{Input, Menu};

    #[test]
    fn every_submenu_points_at_a_page_and_ids_are_unique() {
        let pages = pages();
        let mut ids = std::collections::HashSet::new();
        for p in &pages {
            assert!(!p.title.is_empty() && !p.items.is_empty(), "{}", p.title);
            for item in &p.items {
                assert!(ids.insert(item.id), "{} twice", item.id);
                if let Kind::Submenu(to) = item.kind {
                    assert!(to < pages.len());
                }
            }
        }
        let tabs: Vec<_> = pages.iter().filter(|p| p.tab).map(|p| p.title).collect();
        assert_eq!(
            tabs,
            [
                "玩家",
                "角色",
                "武器",
                "载具",
                "摩托车",
                "船只",
                "飞机",
                "传送",
                "世界",
                "设置"
            ]
        );
        assert_eq!(pages.iter().filter(|p| p.tab).count(), TABS);
    }

    #[test]
    fn vipers_rows_are_there_in_vipers_order() {
        let p = pages();
        let labels = |i: usize| p[i].items.iter().map(|i| i.label).collect::<Vec<_>>();
        assert_eq!(
            labels(PLAYER)[..13],
            [
                // v0.5.5: acedeeno's most-used rows first, in his order.
                "无敌模式",
                "永不被通缉",
                "清除通缉等级与热度",
                "治疗",
                "无限弹药",
                "金钱（在线/高风险）",
                "无限耐力",
                "快速奔跑",
                "防弹",
                "防火",
                "防爆",
                "免疫坠落伤害",
                "禁用布娃娃"
            ]
        );
        let vehicles = labels(VEHICLES_PAGE);
        // v0.5.3: Spawn mode is the first row of the Vehicles tab.
        assert_eq!(vehicles[0], "生成模式");
        let vehicles = &vehicles[1..];
        assert_eq!(vehicles[0], "当前载具");
        assert_eq!(
            &vehicles[1..6],
            [
                "翻正",
                "加速",
                "载具无敌",
                "引擎",
                "增强动力"
            ]
        );
        assert_eq!(vehicles[6], "更多载具选项");
        assert_eq!(vehicles[7], "生成");
        assert_eq!(
            labels(WORLD)[..15],
            [
                // v0.5.5: Clear area first, then the four traffic and pedestrian rows.
                "清除区域",
                "交通",
                "交通密度",
                "行人",
                "行人密度",
                "早晨",
                "中午",
                "傍晚",
                "夜晚",
                "冻结时间",
                "天气",
                "慢动作",
                "跳过任务",
                "失败时跳过检查点",
                "跳过过场动画"
            ]
        );
        assert!(
            p[WEAPONS_PAGE].items.len() > 2 + WEAPONS.len(),
            "headers plus weapons"
        );
        assert_eq!(
            p[WEAPONS_PAGE].items.iter().filter(|i| !i.header).count(),
            // v0.5.5: plus Explosive bullets and One-shot kills, moved here from Player.
            // v0.5.5: plus Fully mod my gun.
            5 + WEAPON_SETS.len() + WEAPONS.len()
        );
        assert_eq!(
            p[VEHICLES_PAGE]
                .items
                .iter()
                .filter(|i| i.id.starts_with(MODEL_PREFIX))
                .count()
                + p[MOTORBIKES_PAGE]
                    .items
                    .iter()
                    .filter(|i| !i.header)
                    .count()
                + p[BOATS_PAGE].items.len()
                + p[AIRCRAFT_PAGE].items.len(),
            crate::catalog::VEHICLES.len()
        );
    }

    #[test]
    fn the_character_page_lists_vipers_three_then_every_ped() {
        let p = pages();
        let items = &p[CHARACTER].items;
        assert_eq!(items[0].id, "swap.lead");
        assert_eq!(items[1].id, "swap.nearest");
        assert_eq!(items[2].id, "ped.yourself");
        assert_eq!(items[3].label, "Jason");
        assert_eq!(ped_hash(items[3].id), Some(peds::JASON));
        assert_eq!(items[4].label, "Lucia");
        assert_eq!(items[5].label, "Mandy");
        assert_eq!(items[6].label, "Vicki");
        assert_eq!(ped_hash(items[6].id), Some(peds::VICKI));
        assert_eq!(
            items.len(),
            3 + PEDS.len(),
            "Switch, nearest, Yourself + every catalog ped, Jason/Lucia/Mandy/Vicki not repeated"
        );
        for item in &items[..7] {
            assert!(
                item.badge.has(crate::model::Badge::NEW)
                    && item.badge.has(crate::model::Badge::TEST),
                "{}",
                item.id
            );
        }
        assert!(p[CHARACTER].searchable);
        assert!(p[VEHICLES_PAGE].searchable && p[WEAPONS_PAGE].searchable);
        assert!(!p[PLAYER].searchable);
        let hashes: Vec<_> = items.iter().filter_map(|i| ped_hash(i.id)).collect();
        assert_eq!(
            hashes.len(),
            hashes
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len()
        );
    }

    #[test]
    fn no_boat_helicopter_or_plane_is_left_in_the_vehicles_tab_and_each_is_in_its_own() {
        use crate::classes::{AIRCRAFT, BOATS, Class, class_of};
        use crate::model::Badge;
        let p = pages();
        let models = |page: usize| -> Vec<&str> {
            p[page]
                .items
                .iter()
                .filter(|i| i.id.starts_with(MODEL_PREFIX))
                .map(|i| &i.id[MODEL_PREFIX.len()..])
                .collect()
        };
        let (mut cars, boats, air) = (
            models(VEHICLES_PAGE),
            models(BOATS_PAGE),
            models(AIRCRAFT_PAGE),
        );
        cars.extend(models(MOTORBIKES_PAGE));
        // What the game's category table says each of the 14 is (gta6master's export of it).
        let moved_boats = [
            "blade500",
            "clarion",
            "cretacean",
            "flatdeck",
            "fortune",
            "hemming",
            "nepa",
            "rhode",
            "tao",
            "torlan",
        ];
        let moved_air = ["216cstreamer", "crake", "dzy200", "dzy80"];
        for m in moved_boats {
            assert!(boats.contains(&m), "{m} is not in the Boats tab");
        }
        for m in moved_air {
            assert!(air.contains(&m), "{m} is not in the Aircraft tab");
        }
        assert!(!BOATS.is_empty() && !AIRCRAFT.is_empty());
        for m in &cars {
            assert_eq!(class_of(m), Class::Land, "{m} is in the Vehicles tab");
        }
        assert!(boats.iter().all(|m| class_of(m) == Class::Boat));
        assert!(
            air.iter()
                .all(|m| matches!(class_of(m), Class::Aircraft { .. }))
        );
        assert_eq!(boats.len(), BOATS.len());
        assert_eq!(air.len(), AIRCRAFT.len());
        for m in MOVED_IN_V0_4_8 {
            assert!(!cars.contains(&m), "{m} still in the Vehicles tab");
            let item = p
                .iter()
                .flat_map(|p| p.items.iter())
                .find(|i| i.id[MODEL_PREFIX.len()..] == *m)
                .unwrap_or_else(|| panic!("{m} is in neither the Boats nor the Aircraft tab"));
            assert!(item.badge.has(Badge::TEST), "{m} is not starred orange");
        }
    }

    #[test]
    fn boats_and_aircraft_have_their_own_pages() {
        use crate::classes::{AIRCRAFT, BOATS};
        let p = pages();
        assert_eq!(p[BOATS_PAGE].items.len(), BOATS.len());
        assert_eq!(p[AIRCRAFT_PAGE].items.len(), AIRCRAFT.len());
        assert!(
            p[BOATS_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.dibnah" && i.label == "Calder Dibnah")
        );
        assert!(
            p[BOATS_PAGE]
                .items
                .iter()
                .all(|i| i.help.contains("开阔水域"))
        );
        assert!(
            p[AIRCRAFT_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.buzzard")
        );
        assert!(
            !p[VEHICLES_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.dibnah" || i.id == "model.buzzard")
        );
        assert!(
            p[VEHICLES_PAGE]
                .items
                .iter()
                .any(|i| i.id == "model.trailerboats1")
        );
    }

    #[test]
    fn vehicle_and_weapon_rows_carry_what_the_title_needs() {
        let items = vehicle_items(["  Sanchez ", "mycar", "", "MYCAR"].into_iter());
        assert_eq!(items[0].id, "model.sanchez");
        assert_eq!(
            items[0].label, "sanchez",
            "the user's own list shows its names"
        );
        assert_eq!(items[1].id, "model.mycar");
        assert_eq!(
            items.iter().filter(|i| i.id == "model.sanchez").count(),
            1,
            "no repeat from the built-in list"
        );
        assert_eq!(items.len(), VEHICLES.len() + 1);
        let airbus = items.iter().find(|i| i.id == "model.airbus").unwrap();
        assert_eq!(airbus.label, "Whiffler Airport Bus");
        let duke = weapon_items()
            .into_iter()
            .find(|i| i.label == "Duke 1922")
            .unwrap();
        assert_eq!(weapon_hash(duke.id), Some(0x6370_1876));
        assert_eq!(weapon_hash("weapon.zz"), None);
        assert_eq!(weapon_hash("model.x"), None);
    }

    #[test]
    fn game_features_say_why_they_are_not_there() {
        let mut b = Leonida::new(Box::new(NotYet));
        let mut m = Menu::new(pages(), 11);
        m.handle(Input::Toggle, &mut b);
        let v = m.view(&b);
        assert_eq!(v.caption, "玩家");
        assert_eq!(v.tab, PLAYER);
        // v0.5.8: never greyed out; while the game is still loading, no star either
        assert!(v.rows[0].enabled && v.rows[0].badge == pages()[0].items[0].badge);
        assert!(v.footer_warns && v.footer.contains("ghst-trainer.log"));
        m.handle(Input::Select, &mut b);
        assert!(m.view(&b).footer.starts_with("Not available"));
    }

    #[test]
    fn the_menus_own_rows_work_without_the_game() {
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        knobs::MENU_SCALE.set(1.0);
        let mut b = Leonida::new(Box::new(NotYet));
        assert!(b.available("menu.scale").is_ok());
        b.set("menu.scale", Value::Number(1.25)).unwrap();
        assert_eq!(b.value("menu.scale"), Value::Number(1.25));
        knobs::MENU_SCALE.set(1.0);
        assert!(
            b.set("settings.about", Value::None)
                .unwrap()
                .unwrap()
                .contains("F4")
        );
    }

    #[test]
    fn the_mission_patches_toggle_really_turns_them_on_and_off() {
        // v0.3.1 bug: the Settings toggle fell through to nothing, so Skip mission and Skip checkpoint stayed
        // dimmed whatever was picked (only the ini key worked).
        let _one = knobs::TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut b = Leonida::new(Box::new(NotYet));
        let line = b
            .set("settings.mission_patches", Value::Bool(true))
            .unwrap()
            .unwrap();
        assert!(crate::config::mission_patches());
        assert_eq!(b.value("settings.mission_patches"), Value::Bool(true));
        assert!(line.contains("跳过任务"), "{line}");
        b.set("settings.mission_patches", Value::Bool(false))
            .unwrap();
        assert!(!crate::config::mission_patches());
    }
}

#[cfg(test)]
mod duplicate_tests {
    use super::*;
    use crate::catalog::{VEHICLES, WEAPONS};
    use crate::peds::PEDS;
    use std::collections::HashMap;

    fn dups<T: std::hash::Hash + Eq + std::fmt::Debug + Clone>(
        items: impl Iterator<Item = T>,
    ) -> Vec<T> {
        let mut seen = HashMap::new();
        for i in items {
            *seen.entry(i).or_insert(0usize) += 1;
        }
        seen.into_iter()
            .filter(|(_, n)| *n > 1)
            .map(|(k, _)| k)
            .collect()
    }

    #[test]
    fn no_spawn_list_has_a_duplicate_hash_or_name() {
        assert_eq!(
            dups(VEHICLES.iter().map(|(_, m)| m.to_ascii_lowercase())),
            Vec::<String>::new(),
            "vehicle models"
        );
        assert_eq!(
            dups(VEHICLES.iter().map(|(n, _)| n.to_ascii_lowercase())),
            Vec::<String>::new(),
            "vehicle names"
        );
        assert_eq!(
            dups(WEAPONS.iter().map(|w| w.hash)),
            Vec::<u32>::new(),
            "weapon hashes"
        );
        assert_eq!(
            dups(WEAPONS.iter().map(|w| w.name.to_ascii_lowercase())),
            Vec::<String>::new(),
            "weapon names"
        );
        assert_eq!(
            dups(PEDS.iter().map(|p| p.hash)),
            Vec::<u64>::new(),
            "ped hashes"
        );
        assert_eq!(
            dups(PEDS.iter().map(|p| p.model.to_ascii_lowercase())),
            Vec::<String>::new(),
            "ped models"
        );
    }

    #[test]
    fn no_page_has_a_duplicate_row_label_or_id() {
        for page in pages() {
            // Labels are unique within a group (between two headers): the Attributes page lists the same four
            // attribute names under "Lucia" and under "Jason", which are different rows.
            let grouped = page.items.iter().scan(0usize, |g, i| {
                if i.header {
                    *g += 1;
                }
                Some((*g, i))
            });
            let labels = dups(
                grouped
                    .filter(|(_, i)| !i.header)
                    .map(|(g, i)| (g, i.label.to_ascii_lowercase())),
            );
            assert!(
                labels.is_empty(),
                "{}: duplicate row labels {labels:?}",
                page.title
            );
            let ids = dups(page.items.iter().map(|i| i.id));
            assert!(ids.is_empty(), "{}: duplicate row ids {ids:?}", page.title);
        }
    }

    /// v0.5.1: the spawn tabs (Vehicles with its class headers, Motorbikes, Boats, Aircraft) list every catalog model
    /// exactly once, each under the header of its game class, and no label twice on a tab.
    #[test]
    fn every_vehicle_is_listed_once_under_its_class() {
        use crate::classes::{Group, group_of};
        let p = pages();
        let spawn = [VEHICLES_PAGE, MOTORBIKES_PAGE, BOATS_PAGE, AIRCRAFT_PAGE];
        let mut all = Vec::new();
        for &page in &spawn {
            let mut header: Option<&str> = None;
            let mut labels = Vec::new();
            for i in &p[page].items {
                if i.header {
                    header = Some(i.id);
                    continue;
                }
                let Some(model) = i.id.strip_prefix(MODEL_PREFIX) else {
                    continue;
                };
                all.push(model);
                labels.push(i.label.to_ascii_lowercase());
                match group_of(model) {
                    Some(g) => {
                        assert_eq!(header, Some(g.id()), "{model} under the wrong header");
                        assert_eq!(
                            page == MOTORBIKES_PAGE,
                            g.motorbike(),
                            "{model} on the wrong tab"
                        );
                    }
                    None => assert!(
                        page == BOATS_PAGE || page == AIRCRAFT_PAGE,
                        "{model} has no class"
                    ),
                }
            }
            assert_eq!(
                dups(labels.into_iter()),
                Vec::<String>::new(),
                "{}: duplicate labels",
                p[page].title
            );
        }
        assert_eq!(
            dups(all.iter().copied()),
            Vec::<&str>::new(),
            "a model on two tabs or twice"
        );
        assert_eq!(all.len(), VEHICLES.len());
        for (_, m) in VEHICLES {
            assert!(all.contains(&m), "{m} missing");
        }
        // Each header once, and only with rows under it.
        for &page in &spawn {
            let headers: Vec<&str> = p[page]
                .items
                .iter()
                .filter(|i| i.header)
                .map(|i| i.id)
                .collect();
            assert_eq!(dups(headers.iter().copied()), Vec::<&str>::new());
        }
        let count = |g: Group| {
            VEHICLES
                .iter()
                .filter(|(_, m)| group_of(m) == Some(g))
                .count()
        };
        assert_eq!(count(Group::Motorcycles) + count(Group::Bicycles), 27);
        assert_eq!(
            p[MOTORBIKES_PAGE]
                .items
                .iter()
                .filter(|i| !i.header)
                .count(),
            27
        );
        assert_eq!(count(Group::Exotic), 7);
        assert_eq!(count(Group::Regular), 52);
    }

    #[test]
    fn a_listed_model_the_catalog_lacks_goes_under_your_list() {
        let split = by_class(vehicle_items(["mycar", "sanchez"].into_iter()));
        assert_eq!(split.vehicles[0].id, "hdr.cars.yours");
        assert_eq!(split.vehicles[1].id, "model.mycar");
        assert!(split.vehicles.iter().all(|i| i.id != "model.sanchez"));
        assert!(split.motorbikes.iter().any(|i| i.id == "model.sanchez"));
    }

    #[test]
    fn the_money_page_is_the_eight_presets_and_the_status() {
        let p = pages();
        let money = p.iter().find(|p| p.title == "金钱").unwrap();
        let labels: Vec<&str> = money.items.iter().map(|i| i.label).collect();
        assert_eq!(
            labels,
            [
                "+$10,000",
                "+$20,000",
                "+$30,000",
                "+$40,000",
                "+$100,000",
                "+$200,000",
                "+$500,000",
                "+$1,000,000",
                "钱包与银行状态",
                "BuckMe 银行",
                "+$10,000 存入 BuckMe",
                "+$100,000 存入 BuckMe",
                "+$1,000,000 存入 BuckMe",
                "+$10,000,000 存入 BuckMe"
            ]
        );
    }

    #[test]
    fn the_v0_5_4_rows_are_there_once_orange_and_name_no_hotkey() {
        use crate::model::Badge;
        let p = pages();
        let all: Vec<&Item> = p.iter().flat_map(|p| p.items.iter()).collect();
        let find = |id: &str| -> &Item {
            let hits: Vec<_> = all.iter().filter(|i| i.id == id).collect();
            assert_eq!(hits.len(), 1, "{id}");
            hits[0]
        };
        let orange = [
            "bank.add.10000",
            "bank.add.100000",
            "bank.add.1000000",
            "bank.add.10000000",
            "custom.max_all",
            "custom.engine",
            "custom.transmission",
            "custom.brakes",
            "custom.suspension",
            "custom.primary",
            "custom.secondary",
            "custom.paint3",
            "custom.tint",
            "custom.neon_colour",
            "custom.wheels",
            "go.rims",
            "custom.random",
            "unlock.all",
            "unlock.keep",
            "garage.list",
            "garage.spawn_all",
            "garage.clear",
            "fuel.refuel",
            "fuel.infinite",
            "vehicle.speedo",
            "player.regen",
            "teleport.undo",
            "world.waypoint",
        ];
        for id in orange {
            let item = find(id);
            assert!(item.badge.has(Badge::TEST), "{id} is not orange");
            for key in ["(F", "Shift+", "Ctrl+", "Hotkey"] {
                assert!(
                    !item.label.contains(key) && !item.help.contains(key),
                    "{id} names a hotkey"
                );
            }
        }
        for id in [
            "custom.stock",
            "custom.livery",
            "custom.body",
            "custom.plates",
            "custom.horn",
            "custom.siren",
            "custom.tires",
            "custom.spoiler",
            "custom.bumpers",
            "custom.hood",
            "custom.skirts",
            "custom.exhaust",
            "custom.roof",
            "custom.interior",
            "custom.seats",
            "custom.tail_tint",
            "custom.pearlescent",
        ] {
            let item = find(id);
            assert!(
                item.badge.has(Badge::TEST) && !item.badge.has(Badge::PENDING),
                "{id} is enabled with an orange star"
            );
            assert!(
                item.help.contains("可能无效"),
                "{id} says it may not work"
            );
        }
        assert!(
            find("bank.add.10000")
                .help
                .starts_with("请先备份存档")
        );
        assert!(find("unlock.all").help.contains("请先备份存档"));
        let rims: Vec<_> = p[RIMS_PAGE].items.iter().collect();
        assert_eq!(rims.len(), crate::parts_data::RIMS.len());
        assert!(
            rims.iter()
                .all(|i| crate::kit::rim_part(i.id).is_some() && i.badge.has(Badge::TEST))
        );
        assert!(p[RIMS_PAGE].searchable);
    }

    #[test]
    fn no_two_rows_share_an_id_and_only_the_known_labels_repeat() {
        let pages = pages();
        let rows: Vec<&Item> = pages.iter().flat_map(|p| p.items.iter()).collect();
        let mut ids: Vec<&str> = rows.iter().map(|i| i.id).collect();
        ids.sort_unstable();
        let before = ids.len();
        ids.dedup();
        assert_eq!(before, ids.len(), "two rows share an id");
        // The labels that repeat on purpose (a different thing each time, or the same switch kept in two places):
        // Wanted level (set / read-out), Engine (on-off / part), Weather (page / choice), Allow mission script
        // patches (World and Settings: one switch), and the attribute names of Lucia and Jason (+ Health read-out).
        let known = [
            "通缉等级",
            "引擎",
            "天气",
            "允许任务脚本补丁",
            "生命",
            "耐力",
            "近战",
            "专注",
        ];
        let mut seen = std::collections::HashMap::<&str, usize>::new();
        for r in rows.iter().filter(|r| !r.header) {
            *seen.entry(r.label).or_default() += 1;
        }
        let repeated: Vec<&&str> = seen
            .iter()
            .filter(|(l, n)| **n > 1 && !known.contains(l))
            .map(|(l, _)| l)
            .collect();
        assert!(
            repeated.is_empty(),
            "a label repeats that is not on the list: {repeated:?}"
        );
    }
    #[test]
    fn the_most_used_rows_are_at_the_top_of_their_pages_and_the_rest_keep_their_order() {
        use crate::model::Badge;
        let p = pages();
        let labels = |i: usize| p[i].items.iter().map(|i| i.label).collect::<Vec<_>>();
        let ids = |i: usize| p[i].items.iter().map(|i| i.id).collect::<Vec<_>>();
        // Player: his eight first, then the others in their old order, without the two moved weapon rows.
        assert_eq!(
            labels(PLAYER)[..8],
            [
                "无敌模式",
                "永不被通缉",
                "清除通缉等级与热度",
                "治疗",
                "无限弹药",
                "金钱（在线/高风险）",
                "无限耐力",
                "快速奔跑"
            ]
        );
        assert_eq!(
            ids(PLAYER)[8..],
            [
                "player.proof_bullet",
                "player.proof_fire",
                "player.proof_explosion",
                "player.proof_fall",
                "player.no_ragdoll",
                "go.character",
                "player.relationship",
                "player.criminal",
                "player.wanted",
                "hdr.player.more",
                "more.invisible",
                "more.police_ignore",
                "more.everyone_ignore",
                "more.super_jump",
                "more.noclip",
                "more.freeze",
                "more.breath",
                "more.armour",
                "player.regen",
                "go.attributes"
            ]
        );
        // Weapons: the two moved rows first, same ids, orange star, then the old rows.
        assert_eq!(
            labels(WEAPONS_PAGE)[..5],
            [
                "爆炸子弹",
                "一击必杀",
                "完全改装手中武器",
                "给予方式",
                "给予整套装备"
            ]
        );
        assert_eq!(ids(WEAPONS_PAGE)[..2], ["more.explosive", "more.one_shot"]);
        for item in &p[WEAPONS_PAGE].items[..2] {
            assert!(
                item.badge.has(Badge::TEST),
                "{} has the orange star",
                item.label
            );
            assert!(item.pinned, "{} stays while a filter is typed", item.label);
        }
        assert!(
            !ids(PLAYER).contains(&"more.explosive") && !ids(PLAYER).contains(&"more.one_shot")
        );
        // Each moved row is there once in the whole menu.
        let all: Vec<&str> = p
            .iter()
            .flat_map(|p| p.items.iter().map(|i| i.id))
            .collect();
        assert_eq!(all.iter().filter(|id| **id == "more.explosive").count(), 1);
        assert_eq!(all.iter().filter(|id| **id == "more.one_shot").count(), 1);
        // Teleport: Teleport to waypoint first (it already was).
        assert_eq!(labels(TELEPORT)[0], "传送到航点");
        // World: Clear area first.
        assert_eq!(labels(WORLD)[0], "清除区域");
    }
}
