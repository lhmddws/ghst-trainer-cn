//! Simplified Chinese UI text for GHST Trainer.
//! Internal ids, logs, model names and native identifiers stay unchanged.

use std::sync::LazyLock;

mod feedback;
mod vehicles;

/// Every non-ASCII character needed by shipped menu text.
pub static GLYPHS: LazyLock<String> = LazyLock::new(|| {
    let text = concat!(
        include_str!("locale.rs"),
        include_str!("locale/feedback.rs"),
        include_str!("locale/vehicles.rs"),
        include_str!("tree.rs"),
        include_str!("paint.rs"),
    );
    let mut chars: Vec<char> = text.chars().filter(|c| !c.is_ascii()).collect();
    chars.sort_unstable();
    chars.dedup();
    chars.into_iter().collect()
});

const EXACT: &[(&str, &str)] = &[
    ("Right", "右侧"), ("Left", "左侧"), ("Full", "完整"), ("Reduced", "降低"),
    ("Off", "关闭"), ("Low", "低"), ("Medium", "中"), ("High", "高"),
    ("Normal", "正常"), ("Very low", "极低"), ("Always on", "始终开启"),
    ("None", "无"), ("Your list", "自定义列表"),
    ("1/4 - Running on Empty", "1/4 - 入不敷出"), ("2/4 - Not So Hot", "2/4 - 不太热"),
    ("3/4 - Crazy in Love", "3/4 - 疯狂热恋"), ("4/4 - Hot Together", "4/4 - 热情相伴"),
    ("1/4 - Psycho", "1/4 - 精神失常"), ("2/4 - Violent", "2/4 - 暴力倾向"),
    ("3/4 - Hardened", "3/4 - 老练罪犯"), ("4/4 - Professional", "4/4 - 职业罪犯"),
    ("Regular (compacts, sedans, coupes)", "普通车辆（微型车、轿车、跑车）"),
    ("SUVs & pickups", "SUV 与皮卡"), ("Muscle", "肌肉车"), ("Sports", "跑车"),
    ("Exotic (super)", "超跑"), ("Classics", "经典车"), ("Off-road", "越野车"),
    ("Vans, buses & utility", "厢式车、巴士与多用途车"), ("Trucks & industrial", "卡车与工业车辆"),
    ("Emergency", "应急车辆"), ("Military", "军用车辆"), ("Trailers", "拖车"),
    ("Trains", "列车"), ("Motorcycles", "摩托车"), ("Bicycles", "自行车"),
    ("Pistol", "手枪"), ("Revolver", "左轮手枪"), ("SMG", "冲锋枪"),
    ("Shotgun", "霰弹枪"), ("Rifle", "步枪"), ("Sniper", "狙击枪"),
    ("Heavy", "重型武器"), ("Launcher", "发射器"), ("Thrown", "投掷武器"),
    ("Sunny", "晴朗"), ("Clear", "晴空"), ("Misty", "薄雾"),
    ("Fog", "浓雾"), ("Clouds", "多云"), ("Overcast", "阴天"),
    ("Rain", "大雨"), ("Thunder", "雷声"), ("Thunderstorm", "雷暴"),
    ("Ready", "就绪"), ("Starting", "启动中"), ("PREVIEW", "预览"),
    ("No picture", "没有图片"), ("Type", "输入"), ("Move", "移动"),
    ("Select", "选择"), ("Erase", "擦除"), ("Adjust", "调整"),
    ("Back", "返回"), ("Tabs", "标签页"), ("Clear search", "清除搜索"),
    ("Player", "玩家"), ("Character", "角色"), ("Weapons", "武器"),
    ("Vehicles", "载具"), ("Motorbikes", "摩托车"), ("Boats", "船只"),
    ("Aircraft", "飞机"), ("Teleport", "传送"), ("World", "世界"), ("Settings", "设置"),
    ("Weather", "天气"), ("Time of day", "时间"), ("Customize", "定制"),
    ("Info", "信息"), ("Attributes", "属性"), ("Money", "金钱"),
    ("More vehicle options", "更多载具选项"), ("Rims", "轮圈"),
    ("God mode", "无敌模式"), ("Never wanted", "永不被通缉"),
    ("Clear wanted level and heat", "清除通缉等级与热度"), ("Heal", "治疗"),
    ("Infinite ammo", "无限弹药"), ("Money (ONLINE/RISKY)", "金钱（在线/高风险）"),
    ("Infinite stamina", "无限耐力"), ("Fast run", "快速奔跑"),
    ("Bulletproof", "防弹"), ("Fireproof", "防火"), ("Explosion-proof", "防爆"),
    ("No fall damage", "免疫坠落伤害"), ("No ragdoll", "禁用布娃娃"),
    ("Relationship status", "关系状态"), ("Criminal status", "犯罪状态"),
    ("Wanted level", "通缉等级"), ("More (v0.4.0)", "更多（v0.4.0）"),
    ("Invisible", "隐身"), ("Police ignore you", "警察无视你"),
    ("Everyone ignores you", "所有人无视你"), ("Super jump", "超级跳"),
    ("Noclip", "穿墙飞行"), ("Freeze in place", "原地冻结"), ("Long breath", "长时间闭气"),
    ("Refill vitals and armour", "补满生命与护甲"), ("Health regen", "生命恢复"),
    ("Switch Jason / Lucia", "切换杰森 / 露西亚"), ("Play as nearest person", "扮演最近的人"),
    ("Yourself", "自己"), ("Explosive bullets", "爆炸子弹"), ("One-shot kills", "一击必杀"),
    ("Fully mod my gun", "完全改装手中武器"), ("Give to", "给予方式"), ("Give loadout", "给予整套装备"),
    ("Spawn mode", "生成模式"), ("Current vehicle", "当前载具"), ("Flip upright", "翻正"),
    ("Boost", "加速"), ("Invincible vehicle", "载具无敌"), ("Engine", "引擎"),
    ("More power", "增强动力"), ("Spawn", "生成"), ("Clear area", "清除区域"),
    ("Traffic", "交通"), ("Traffic level", "交通密度"), ("Pedestrians", "行人"),
    ("Pedestrian level", "行人密度"), ("Freeze time", "冻结时间"), ("Slow motion", "慢动作"),
    ("Skip mission", "跳过任务"), ("Skip checkpoint on fail", "失败时跳过检查点"),
    ("Skip cutscene", "跳过过场动画"), ("Allow mission script patches", "允许任务脚本补丁"),
    ("Spawn companion", "生成伴侣"), ("Spawn prop", "生成道具"), ("Inspect", "检查"),
    ("What am I looking at", "查看注视目标"), ("Sunrise", "日出"),
    ("No random police", "禁用随机警察"), ("No random trains", "禁用随机火车"),
    ("No random boats", "禁用随机船只"), ("People flee", "行人逃跑"),
    ("Gravity", "重力"), ("Rain", "降雨"), ("Wind", "风速"),
    ("Clear screen effects", "清除屏幕效果"), ("Stop camera shake", "停止镜头抖动"),
    ("Next radio track", "下一首广播"), ("Natural", "自然天气"), ("Freeze weather", "冻结天气"),
    ("Hour", "小时"), ("Hour forward", "时间前进一小时"), ("Hour back", "时间后退一小时"),
    ("Sync with system", "与系统时间同步"), ("Menu size", "菜单大小"), ("Menu side", "菜单位置"),
    ("Panel opacity", "面板透明度"), ("Motion", "动画"), ("Previews", "预览"),
    ("Ghost preview", "幽灵预览"), ("Stars", "标记说明"), ("About", "关于"),
    ("Fix tyres", "修复轮胎"), ("Bulletproof tyres", "防爆轮胎"), ("Auto repair", "自动维修"),
    ("Invisible vehicle", "载具隐身"), ("Seatbelt", "安全带"), ("Open doors", "打开车门"),
    ("Shut doors", "关闭车门"), ("Lock doors", "锁定车门"), ("Unlock doors", "解锁车门"),
    ("Clean spawned cars", "生成干净载具"), ("Remove tracker", "移除追踪器"), ("Register vehicle", "登记载具"),
    ("Lights", "车灯"), ("Windows down", "降下车窗"), ("Windows up", "升起车窗"),
    ("Vehicle jump", "载具跳跃"), ("Instant stop", "立即停车"), ("Power multiplier", "动力倍率"),
    ("Top speed limit", "最高速度限制"), ("Dirt", "脏污程度"), ("Enter nearest vehicle", "进入最近载具"),
    ("Explode vehicle", "引爆载具"), ("NOS", "氮气"), ("NOS strength", "氮气强度"),
    ("JUGGERNAUT", "重装碾压"), ("JUGGERNAUT strength", "碾压力度"), ("My cars", "我的车辆"),
    ("List my cars", "列出我的车辆"), ("Spawn all my cars around me", "在身边生成我的全部车辆"),
    ("Clear my spawned cars", "清除生成的我的车辆"), ("Fuel & gauges", "燃油与仪表"),
    ("Refuel", "加油"), ("Infinite fuel", "无限燃油"), ("Speedometer", "速度计"),
    ("Unlocks", "解锁"), ("Unlock all car parts & weapons", "解锁全部车辆部件与武器"),
    ("Keep them unlocked", "保持解锁"), ("Nitrous", "氮气系统"), ("Performance", "性能"),
    ("Max all performance", "性能全部最大化"), ("Transmission", "变速箱"), ("Brakes", "刹车"),
    ("Suspension", "悬挂"), ("Cosmetics", "外观"), ("Primary colour", "主颜色"),
    ("Secondary colour", "次颜色"), ("Third colour", "第三颜色"), ("Window tint", "车窗色"),
    ("Neon kit", "霓虹套件"), ("Wheel style", "轮毂样式"), ("Random custom", "随机定制"),
    ("Stock", "原厂状态"), ("Neon front", "前霓虹"), ("Neon sides", "侧面霓虹"), ("Neon rear", "后霓虹"),
    ("Light colour", "灯光颜色"), ("Livery", "涂装"), ("Body parts", "车身部件"), ("Plates", "车牌"),
    ("Horn", "喇叭"), ("Siren", "警报器"), ("Tires", "轮胎"), ("Spoiler", "扰流板"),
    ("Bumpers", "保险杠"), ("Hood", "引擎盖"), ("Side skirts", "侧裙"), ("Exhaust", "排气"),
    ("Roof", "车顶"), ("Interior", "内饰"), ("Seats", "座椅"), ("Tail light tint", "尾灯颜色"),
    ("Pearlescent", "珠光漆"), ("Teleport to waypoint", "传送到航点"), ("Teleport vehicle to waypoint", "将载具传送到航点"),
    ("Save position", "保存位置"), ("Saved position", "已保存位置"), ("Undo teleport", "撤销传送"),
    ("Forward 10 m", "前进 10 米"), ("Forward 50 m", "前进 50 米"), ("Up 10 m", "上升 10 米"),
    ("Down 10 m", "下降 10 米"), ("Go to the other protagonist", "前往另一位主角"),
    ("Bring the other protagonist", "召回另一位主角"), ("Save position 2", "保存位置 2"),
    ("Position 2", "位置 2"), ("Save position 3", "保存位置 3"), ("Position 3", "位置 3"),
    ("Position", "位置"), ("Speed", "速度"), ("Health", "生命"), ("FPS", "帧率"),
    ("Lucia", "露西亚"), ("Jason", "杰森"), ("Mandy", "曼迪"), ("Vicki", "维姬"),
    ("Health", "生命"), ("Stamina", "耐力"), ("Melee", "近战"), ("Focus", "专注"),
    ("Wallet & bank status", "钱包与银行状态"), ("BuckMe bank", "BuckMe 银行"),
    ("Weapon set: Basic", "武器套装：基础"), ("Weapon set: Gunslinger", "武器套装：枪手"),
    ("Weapon set: Heavy", "武器套装：重型"), ("Weapon set: Stealth", "武器套装：潜行"),
    ("Right", "右侧"), ("Left", "左侧"), ("Full", "完整"), ("Reduced", "降低"), ("Off", "关闭"),
    ("Story", "剧情默认"), ("On me", "放入背包"), ("On floor", "放在地上"),
    ("In front", "前方"), ("Inside", "内部"), ("Low", "低"), ("Medium", "中"), ("High", "高"),
    ("Normal", "正常"), ("Very low", "极低"), ("Always on", "始终开启"),
    ("Morning", "早晨"), ("Noon", "中午"), ("Evening", "傍晚"), ("Night", "夜晚"),
    ("Sunny", "晴朗"), ("Clear", "晴空"), ("Misty", "薄雾"), ("Fog", "浓雾"),
    ("Clouds", "多云"), ("Overcast", "阴天"), ("Dark overcast", "阴暗阴天"), ("Drizzle", "毛毛雨"),
    ("Shower", "阵雨"), ("Rain", "大雨"), ("Thunder", "雷声"), ("Thunderstorm", "雷暴"),
    ("Hurricane", "飓风"), ("Hail", "冰雹"), ("Sandstorm", "沙尘暴"), ("Extra sunny", "强烈晴天"),
    ("Foggy", "雾天"), ("Smog", "烟雾"), ("Windy", "大风"),
    ("Ready", "就绪"), ("Starting", "启动中"), ("PREVIEW", "预览"), ("No picture", "没有图片"),
    ("Type", "输入"), ("Move", "移动"), ("Select", "选择"), ("Erase", "擦除"),
    ("Adjust", "调整"), ("Back", "返回"), ("Tabs", "标签页"), ("Clear search", "清除搜索"),
];

/// Translate exact UI labels and the numeric option formats used by the menu.
pub fn translate(input: &str) -> String {
    if let Some((_, translated)) = EXACT.iter().find(|(source, _)| *source == input) {
        return (*translated).to_owned();
    }
    if let Some(translated) = vehicles::translate(input) {
        return translated.to_owned();
    }
    if let Some(translated) = feedback::translate(input) {
        return translated;
    }
    if let Some(reason) = input.strip_prefix("May not work here: ") {
        return format!("此处可能无法工作：{}", translate(reason));
    }
    if let Some(reason) = input.strip_prefix("Not available: ") {
        return format!("不可用：{}", translate(reason));
    }
    if let Some(number) = input.strip_suffix(" to BuckMe") {
        return format!("{number} 存入 BuckMe");
    }
    for (english, chinese) in [
        ("Style ", "样式 "), ("Brakes ", "刹车 "), ("Suspension ", "悬挂 "),
        ("Transmission Upgrade Level ", "变速箱升级等级 "),
    ] {
        if let Some(number) = input.strip_prefix(english)
            && !number.is_empty() && number.bytes().all(|c| c.is_ascii_digit())
        {
            return format!("{chinese}{number}");
        }
    }
    if let Some((index, name)) = input.split_once(": ")
        && !index.is_empty() && index.bytes().all(|c| c.is_ascii_digit())
    {
        for (english, chinese) in [
            ("Engine Upgrade Stage ", "引擎升级阶段 "),
            ("Motor Upgrade Stage ", "电机升级阶段 "),
        ] {
            if let Some(level) = name.strip_prefix(english) {
                return format!("{index}：{chinese}{level}");
            }
        }
    }
    input.to_owned()
}
