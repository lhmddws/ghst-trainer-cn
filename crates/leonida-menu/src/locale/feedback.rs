use std::borrow::Cow;

const EXACT: &[(&str, &str)] = &[
    ("Not available: the title's code was not found or not hooked in this run (see ghst-trainer.log).", "不可用：本次运行未找到游戏代码或未挂接成功（见 ghst-trainer.log）。"),
    ("Not available: the title's code for the player was not found in this run (see ghst-trainer.log).", "不可用：本次运行未找到游戏的玩家代码（见 ghst-trainer.log）。"),
    ("Stopped: the trainer's own work in the title failed once (see ghst-trainer.log).", "已停止：修改器在游戏中的操作发生过失败（见 ghst-trainer.log）。"),
    ("Not in this executable: the title's code for it was not found (another build).", "当前可执行文件不支持：未找到对应的游戏代码（游戏版本不同）。"),
    ("Not in this executable: the title's code for it was not found.", "当前可执行文件不支持：未找到对应的游戏代码。"),
    ("Not in this executable: the title's natives for teleports were not found.", "当前可执行文件不支持：未找到传送所需的游戏原生函数。"),
    ("Not in this executable: the title's natives for it were not found.", "当前可执行文件不支持：未找到此功能所需的游戏原生函数。"),
    ("Not yet (step 4 of 4, the game's update): hooked and scanned, but the game has not run its update through the hook yet (still loading?).", "尚未就绪（第 4/4 步，游戏更新）：已挂接并扫描，但游戏尚未通过挂钩执行更新（仍在加载？）。"),
    ("Not yet (in the world): the game runs through the hook, but it has no player yet (loading screen, menu or cutscene?).", "尚未进入世界：游戏已通过挂钩运行，但玩家尚未出现（加载画面、菜单或过场动画？）。"),
    ("Not yet (step 3 of 4, the scan): the game's code is being set up.", "尚未就绪（第 3/4 步，扫描）：正在设置游戏代码。"),
    ("Not yet: the title's weather types are not loaded.", "尚未就绪：游戏天气类型尚未加载。"),
    ("Not yet: the executable has not been checked.", "尚未就绪：尚未检查可执行文件。"),
    ("Wallet & bank status: not yet, the executable has not been checked.", "钱包和银行状态：尚未就绪，尚未检查可执行文件。"),
    ("Dimmed: no verified way to do this in this game yet.", "已禁用：尚无经验证可在本游戏中实现此功能的方法。"),
    ("Nothing saved yet: use Save position first.", "尚未保存位置：请先使用“保存位置”。"),
    ("Nothing saved yet.", "尚未保存位置。"),
    ("The player's heading is not known.", "无法确定玩家朝向。"),
    ("Use Left and Right to change it.", "使用左右键调整。"),
    ("Healing: natives first, the game's cheat if still short.", "正在治疗：先调用原生函数，未完全恢复时再使用游戏秘籍。"),
    ("Written to ghst-trainer.log.", "已写入 ghst-trainer.log。"),
    ("Wallet & bank status: asked the game; see the footer and ghst-trainer.log.", "已请求查询钱包和银行状态；请查看底栏和 ghst-trainer.log。"),
    ("Asked for the weather to follow its cycle.", "已请求恢复自然天气循环。"),
    ("Fully mod my gun: no way to fit weapon parts is shown working on this build, so nothing was changed (gun mod: in ghst-trainer.log).", "完整改装当前武器：尚未证实当前游戏版本支持安装武器配件，因此未作更改（见 ghst-trainer.log 的 gun mod: 记录）。"),
    ("Weapons will be dropped as pickups at your feet.", "武器将作为拾取物掉落在脚边。"),
    ("Weapons will be given into your inventory.", "武器将直接放入背包。"),
    ("Asked to switch to the other lead (Jason or Lucia).", "已请求切换到另一位主角（Jason 或 Lucia）。"),
    ("Asked to play as the nearest person.", "已请求扮演最近的人物。"),
    ("Asked to switch back to your own character.", "已请求切回自己的角色。"),
    ("Asked to move your vehicle to the road nearest the waypoint (tpveh: lines in the log).", "已请求将载具移到航点附近的道路上（见日志中的 tpveh: 记录）。"),
    ("Asked to clear the wanted level and the heat.", "已请求清除通缉等级和热度。"),
    ("God mode: the title is asked to make the player invincible.", "无敌模式：已请求游戏使玩家无敌。"),
    ("God mode off.", "无敌模式已关闭。"),
    ("The wanted level is cleared whenever it rises.", "通缉等级上升时将自动清除。"),
    ("The wanted level is the title's again.", "通缉等级已恢复由游戏控制。"),
    ("Asked for an hour on.", "已请求将时间向前调整一小时。"),
    ("Asked for an hour back.", "已请求将时间向后调整一小时。"),
    ("Asked for the clock to stop.", "已请求暂停游戏时间。"),
    ("Asked for the clock to run.", "已请求恢复游戏时间流动。"),
    ("The time of day follows the PC's clock.", "游戏时间将跟随电脑时钟。"),
    ("The time of day is the title's again.", "时间已恢复由游戏控制。"),
    ("No such weather.", "没有此天气类型。"),
    ("The title's weather types are not loaded.", "游戏天气类型尚未加载。"),
    ("Asked for the weather to stay as it is.", "已请求保持当前天气。"),
    ("Asked for the weather to run again.", "已请求恢复天气变化。"),
    ("BuckMe: the last deposit is still being checked; wait a moment.", "BuckMe：上一笔存款仍在确认中，请稍候。"),
    ("Asked for the best engine and transmission parts.", "已请求安装最佳引擎和变速箱部件。"),
    ("Asked for a random custom look.", "已请求随机改装外观。"),
    ("Asked to take off the parts GHST put on this vehicle.", "已请求移除 GHST 为此载具安装的部件。"),
    ("Unlocks: looking for what is locked (unlock: lines in the log).", "解锁：正在查找锁定的项目（见日志中的 unlock: 记录）。"),
    ("Reading your garage (garage: lines in the log).", "正在读取车库（见日志中的 garage: 记录）。"),
    ("Your cars are still being brought; wait for it to finish.", "仍在调取你的车辆，请等待完成。"),
    ("Bringing your cars around you, a few at a time.", "正在分批将你的车辆调到周围。"),
    ("Removing the cars Spawn all my cars made.", "正在移除“生成我的所有车辆”创建的载具。"),
    ("Asked to fill the tank.", "已请求加满油箱。"),
    ("No teleport to undo yet.", "尚无可撤销的传送。"),
    ("Asked to go back to where the last teleport started.", "已请求返回上次传送前的位置。"),
    ("Best engine and transmission asked for: the game keeps the ones made for this car.", "已请求最佳引擎和变速箱：游戏只会保留适用于此车辆的部件。"),
    ("Tank filled.", "油箱已加满。"),
    ("Stock: GHST hasn't changed this vehicle, so there's nothing to take off.", "恢复原厂：GHST 未改装此载具，没有可移除的部件。"),
    ("Neon on (all zones together; untested, may not work).", "霓虹灯已开启（全部区域；未经测试，可能无效）。"),
    ("Neon off asked for (all zones together; untested, may not work).", "已请求关闭霓虹灯（全部区域；未经测试，可能无效）。"),
    ("BuckMe: your account is at its limit.", "BuckMe：账户余额已达上限。"),
    ("BuckMe: the game didn't take the payment; try again outside a mission.", "BuckMe：游戏未接受这笔款项；请在任务外重试。"),
    ("Unlocks: nothing is locked.", "解锁：没有锁定的项目。"),
    ("Not in this executable: the unlocks need game build 1.0.2.1 (stamp 0x6AF783D4).", "当前可执行文件不支持：解锁需要游戏版本 1.0.2.1（时间戳 0x6AF783D4）。"),
    ("Not in this executable: the game's reward routine is not where Octane found it.", "当前可执行文件不支持：游戏奖励函数不在 Octane 发现的位置。"),
    ("Tracker removal asked of the game (see ghst-trainer.log)", "已请求游戏移除追踪器（见 ghst-trainer.log）"),
    ("Registered: not stolen, owned by you; garage record link in the register: lines of ghst-trainer.log", "已登记：非赃车，归你所有；车库记录关联情况见 ghst-trainer.log 的 register: 记录"),
    ("Register did not take (see register: in ghst-trainer.log)", "登记未生效（见 ghst-trainer.log 的 register: 记录）"),
    ("Turn on Allow mission script patches in Settings first (off by default so this cannot clash with other mods).", "请先在设置中开启“允许任务脚本补丁”（默认关闭，以免与其他模组冲突）。"),
    ("Skip checkpoint on fail: applied to this mission.", "失败时跳过检查点：已应用于当前任务。"),
    ("skip checkpoint on fail: on, waiting: no mission is loaded; patched when one loads", "失败时跳过检查点：已开启，等待任务加载后应用补丁"),
    ("No mission is active.", "当前没有进行中的任务。"),
    ("Skip mission armed.", "跳过任务已准备就绪。"),
    ("No cutscene could be skipped now (none playing).", "当前无法跳过过场动画（没有正在播放的动画）。"),
    ("No cutscene could be skipped now (none playing, or not skippable yet: Settings > Allow mission script patches lets it force one).", "当前无法跳过过场动画（没有正在播放的动画，或暂不可跳过；可在“设置 > 允许任务脚本补丁”中允许强制跳过）。"),
    ("Nothing ahead", "前方没有目标"),
    ("Companion spawned", "同伴已生成"),
    ("Prop placed", "道具已放置"),
    ("Money is still being added; wait for it to finish.", "仍在添加金钱，请等待完成。"),
    ("No wallet limit on: the wallet limit went from $20,000 to $2,147,483,647. Add money now goes past $20,000. Turn it off to put $20,000 back.", "钱包无上限已开启：钱包上限从 $20,000 提高到 $2,147,483,647。添加金钱现在可超过 $20,000；关闭此项可恢复 $20,000 上限。"),
    ("No wallet limit off: the wallet limit is $20,000 again.", "钱包无上限已关闭：钱包上限已恢复为 $20,000。"),
    ("No wallet limit: the wallet limit entry could not be written.", "钱包无上限：无法写入钱包上限条目。"),
    ("No wallet limit: the wallet limit entry did not keep the new value.", "钱包无上限：钱包上限条目未保留新值。"),
    ("You are already yourself (no earlier swap to go back from).", "你已经是自己的角色（没有可撤销的角色切换）。"),
    ("character: already yourself", "角色：已经是自己的角色"),
    ("character: back to yourself", "角色：已切回自己的角色"),
    ("the title's code for it was not found", "未找到对应的游戏代码"),
    ("there is no player", "玩家尚未出现"),
    ("no player", "玩家尚未出现"),
    ("no player reference", "没有玩家引用"),
    ("the player has no wanted state", "玩家没有通缉状态"),
    ("the player has no player state", "玩家没有玩家状态数据"),
    ("the player has no inventory", "玩家没有背包"),
    ("the player's inventory was not given", "未取得玩家背包"),
    ("the player's inventory id does not read", "无法读取玩家背包标识"),
    ("the player's id does not read", "无法读取玩家标识"),
    ("the player's position did not read", "无法读取玩家位置"),
    ("the player's heading did not read", "无法读取玩家朝向"),
    ("your position did not read", "无法读取你的位置"),
    ("your heading did not read", "无法读取你的朝向"),
    ("the position does not read", "无法读取位置"),
    ("the place is not a number", "位置包含无效数值"),
    ("you're not in a vehicle", "你当前不在载具内"),
    ("the vehicle info does not read", "无法读取载具信息"),
    ("the vehicle is gone", "载具已不存在"),
    ("the vehicle's id does not read", "无法读取载具标识"),
    ("the vehicle has no physics", "载具没有物理数据"),
    ("the vehicle's axes do not read", "无法读取载具坐标轴"),
    ("the vehicle's axes are not numbers", "载具坐标轴包含无效数值"),
    ("the vehicle's heading is not a number", "载具朝向数值无效"),
    ("the vehicle's rotation is not a number", "载具旋转数值无效"),
    ("your vehicle's model did not read", "无法读取你的载具模型"),
    ("you're in a train, and trains stay on their tracks", "你在火车内；火车只能沿轨道行驶"),
    ("aircraft aren't taken to the waypoint; land and get out first", "无法将飞行器带到航点；请先降落并离开飞行器"),
    ("you are not driving a vehicle (get in the driver's seat of a car, bike or truck)", "你当前未驾驶载具（请坐进汽车、摩托车或卡车的驾驶座）"),
    ("you are in a train, and trains stay on their tracks", "你在火车内；火车只能沿轨道行驶"),
    ("you are in a boat; only land vehicles (cars, bikes, trucks) are teleported", "你在船内；此功能仅传送陆地载具（汽车、摩托车、卡车）"),
    ("you are in an aircraft; only land vehicles (cars, bikes, trucks) are teleported", "你在飞行器内；此功能仅传送陆地载具（汽车、摩托车、卡车）"),
    ("you are not in a vehicle", "你当前不在载具内"),
    ("no road node was found near the waypoint (safer than dropping the vehicle on unknown ground there)", "航点附近没有道路节点（为安全起见，不会将载具放到未知地面上）"),
    ("a character switch is already going on.", "正在切换角色。"),
    ("not during a cutscene (the screen is faded out or a cutscene is playing).", "过场动画期间无法操作（画面已淡出或正在播放动画）。"),
    ("get out of the vehicle first.", "请先离开载具。"),
    ("the game made no script reference for that ped", "游戏未为该人物创建脚本引用"),
    ("the game names no partner character here.", "游戏在此处没有指定搭档角色。"),
    ("the game did not switch.", "游戏未完成角色切换。"),
    ("your own ped is gone.", "你原本的角色实体已不存在。"),
    ("that model is not a ped", "该模型不是人物模型"),
    ("that model is not a vehicle", "该模型不是载具模型"),
    ("the model is not in memory", "模型尚未载入内存"),
    ("the game refused to create it (vehicle pool full or the model not ready)", "游戏拒绝创建载具（载具池已满或模型尚未就绪）"),
    ("the vehicle counter does not read", "无法读取载具计数器"),
    ("the vehicle counter could not be written", "无法写入载具计数器"),
    ("the vehicle pool is not there", "载具池不存在"),
    ("the vehicle pool does not read", "无法读取载具池"),
    ("the vehicle pool's slots do not read", "无法读取载具池槽位"),
    ("the clock does not read", "无法读取游戏时钟"),
    ("the clock's switch could not be written", "无法写入游戏时钟开关"),
    ("the weather table does not read", "无法读取天气表"),
    ("you are spawning a vehicle", "正在生成载具"),
    ("the title's cheat table was not found", "未找到游戏秘籍表"),
    ("the vehicle cheats call different functions", "载具秘籍调用的函数不同"),
    ("heal: the natives were not found", "治疗：未找到原生函数"),
    ("neither the heal natives nor the game's cheat were found", "未找到治疗原生函数或游戏治疗秘籍"),
    ("the wanted natives were not found", "未找到通缉原生函数"),
    ("super::PLAYER_PED_ID was not found", "未找到 super::PLAYER_PED_ID"),
    ("an attribute takes a number", "属性需要数值"),
    ("this row is on or off", "此项只能开启或关闭"),
    ("this row takes on or off", "此项只能开启或关闭"),
    ("this row takes a number", "此项需要数值"),
    ("no such part", "没有此部件"),
    ("pick a part with Left and Right", "使用左右键选择部件"),
    ("no teleport to undo", "没有可撤销的传送"),
    ("your inventory's items did not read", "无法读取背包物品"),
    ("you are bringing your cars", "正在调取你的车辆"),
    ("your cars are still being brought", "仍在调取你的车辆"),
    ("no car of yours was found in your garage", "车库内未找到属于你的车辆"),
    ("no vehicle within 50 m", "50 米内没有载具"),
    ("the other character is not available", "另一位角色当前不可用"),
    ("the other character is parked off the map", "另一位角色当前位于地图之外"),
    ("nothing saved in that slot yet", "此槽位尚未保存位置"),
    ("the catalog does not read", "无法读取目录"),
    ("the awards do not read", "无法读取奖励列表"),
    ("an award's items do not read", "无法读取奖励项目"),
    ("the game's list of awards is another one", "游戏奖励列表与预期不同"),
    ("no vehicle part or weapon was found in the catalog", "目录中未找到载具部件或武器"),
    ("a row's flags did not read", "无法读取项目标志"),
    ("a save was loaded while reading", "读取期间加载了存档"),
    ("the table does not read", "无法读取表格"),
    ("the table's rows do not read", "无法读取表格条目"),
    ("the last deposit is still being checked", "上一笔存款仍在确认中"),
    ("the ledger or the account was not found", "未找到账本或账户"),
    ("the game opened no transaction", "游戏未创建交易"),
    ("the new item's bytes do not read", "无法读取新项目数据"),
    ("the no-transaction number does not read", "无法读取无交易标识"),
    ("the game did not commit the transaction", "游戏未提交交易"),
    ("the executable is not 1.0.2.1 (stamp 0x6AF783D4)", "可执行文件不是 1.0.2.1（时间戳 0x6AF783D4）"),
    ("the balance does not read", "无法读取余额"),
    ("the balance would overflow", "余额将溢出"),
    ("money is already being added", "已在添加金钱"),
    ("no amount was asked for", "未指定金额"),
    ("the invalid-transaction value does not read", "无法读取无效交易值"),
    ("the inventory's id does not read", "无法读取背包标识"),
    ("the inventory's storage does not read", "无法读取背包存储"),
    ("the inventory is not ready", "背包尚未就绪"),
    ("the cash currency is not known yet", "尚未确定现金货币类型"),
    ("the cash item's definition does not read", "无法读取现金项目定义"),
    ("the cash definition's limit table does not read", "无法读取现金定义的上限表"),
    ("the cash definition's limit table is not readable", "现金定义的上限表不可读"),
    ("the cash definition has no wallet limit entry (slot 0xf8248dc6)", "现金定义中没有钱包上限条目（槽位 0xf8248dc6）"),
    ("the Money gate did not pass (see the money gate: lines)", "金钱功能检查未通过（见 money gate: 日志记录）"),
    ("no companion model (set companion in ghst-trainer.ini, or stand near a ped)", "没有同伴模型（请在 ghst-trainer.ini 中设置 companion，或站到人物附近）"),
    ("no prop nearby to copy (set prop in ghst-trainer.ini, or stand near a prop)", "附近没有可复制的道具（请在 ghst-trainer.ini 中设置 prop，或站到道具附近）"),
    ("the nearby prop's model did not read", "无法读取附近道具的模型"),
    ("prop: that model is a ped or a vehicle", "道具：该模型属于人物或载具"),
    ("companion: that model is not a ped", "同伴：该模型不是人物"),
    ("companion: the model is not in memory", "同伴：模型尚未载入内存"),
    ("position and heading must be finite", "位置和朝向必须为有限数值"),
    ("ped creation refused (pool full or model not loaded)", "人物创建被拒绝（实体池已满或模型未加载）"),
    ("object creation refused (pool full or unknown model)", "物体创建被拒绝（实体池已满或模型未知）"),
    ("a pool's storage did not read", "无法读取实体池存储"),
    ("the game has no free shape test", "游戏没有空闲的形状检测资源"),
    ("the script thread table did not read", "无法读取脚本线程表"),
    ("skip-checkpoint script bytes did not match this build", "跳过检查点脚本字节与当前游戏版本不符"),
    ("skip-checkpoint script bytes could not be read", "无法读取跳过检查点脚本字节"),
    ("skip-checkpoint could not write script bytes", "无法写入跳过检查点脚本字节"),
    ("skip-mission script bytes did not match this build", "跳过任务脚本字节与当前游戏版本不符"),
    ("skip-mission script bytes could not be read", "无法读取跳过任务脚本字节"),
    ("skip-mission could not write script bytes", "无法写入跳过任务脚本字节"),
    ("skip-mission could not arm the jump", "无法准备跳过任务的跳转"),
    ("Boat not spawned: your position did not read, so the water near you could not be checked.", "未生成船只：无法读取你的位置，因而无法检查附近水域。"),
    ("Aircraft not spawned: you are on the water, and it would sink. Go ashore first (the Dodo and the Sea Sparrow float).", "未生成飞行器：你当前位于水上，飞行器会沉没。请先上岸（Dodo 和 Sea Sparrow 可浮在水上）。"),
    ("no horn part is listed for this model (the game files name no horn slot)", "此模型没有列出喇叭部件（游戏文件未指定喇叭槽位）"),
    ("this model has no parts for this category in its kits", "此模型的套件中没有该类别的部件"),
    ("the spawned vehicle's position did not read", "无法读取生成载具的位置"),
    ("no vehicle reference found at the spawned vehicle's place", "在生成载具的位置未找到载具引用"),
    ("the vehicle found is the one you are in, not the spawned one", "找到的是你当前乘坐的载具，而非生成的载具"),
    ("the game refused the stamina flag", "游戏拒绝设置耐力标志"),
    ("the run multiplier could not be written", "无法写入奔跑倍率"),
    ("the time scale function does not read", "无法读取时间缩放函数"),
    ("the game owns the time scale now (a cutscene or an ability)", "游戏当前控制时间缩放（过场动画或特殊能力）"),
    ("the item registry is not loaded", "物品注册表尚未加载"),
    ("the script's thread could not be started", "无法启动脚本线程"),
    ("the scan thread could not be started", "无法启动扫描线程"),
    ("looking at the game's code failed (a panic; see above)", "检查游戏代码失败（发生 panic；见上方日志）"),
    ("pattern Defer (the game's deferred call) not found (another build of the game?)", "未找到 Defer 特征（游戏延迟调用；游戏版本不同？）"),
    ("it is in no section of the image", "该位置不属于映像中的任何节"),
    ("no unwind entry starts there and it is not 16-byte aligned", "该位置没有展开条目起点，且未按 16 字节对齐"),
    ("its bytes do not read", "无法读取该位置的字节"),
    ("its position setter does not read", "无法读取位置设置函数"),
    ("not found", "未找到"),
    ("not read", "无法读取"),
    ("not loaded", "尚未加载"),
    ("not loaded (not in a mission)", "尚未加载（当前不在任务中）"),
    ("Wallet & bank status: not yet, the executable has not been checked.", "钱包与银行状态：尚未就绪，尚未检查可执行文件。"),
    ("unknown model", "未知模型"),
    ("no fallback", "没有备用方式"),
    ("not a spawn", "不是生成功能"),
    ("relationship is locked by the story", "关系等级已被剧情锁定"),
    ("criminal status is 1-4", "犯罪状态必须为 1 至 4"),
    ("criminal status: no protagonist temperament was found", "犯罪状态：未找到主角性格数据"),
    ("could not match criminal status tier", "无法匹配犯罪状态等级"),
    ("companion: spawned", "同伴：已生成"),
    ("clock stopped", "游戏时间已暂停"),
    ("clock running", "游戏时间已恢复流动"),
    ("weather runs again", "天气已恢复自然变化"),
    ("the jump's page could not be made executable", "无法将跳转所在内存页设为可执行"),
    ("the title's code could not be made writable", "无法将游戏代码设为可写"),
];

// Each {} is one unchanged dynamic field; both sides use fields in the same order.
const TEMPLATES: &[(&str, &str)] = &[
    ("Not yet (step 1 of 4, the game's image): no darner-image-*.dll, victory-image-*.dll or larp-image-*.dll among the {} modules loaded ({} s since GHST loaded; looked again every {} s). Started by Darner, VIctory or LARP/CNF? See ghst-trainer.log.", "尚未就绪（第 1/4 步，游戏映像）：已加载的 {} 个模块中没有 darner-image-*.dll、victory-image-*.dll 或 larp-image-*.dll（GHST 已加载 {} 秒，每 {} 秒重新查找）。是否通过 Darner、VIctory 或 LARP/CNF 启动？见 ghst-trainer.log。"),
    ("Not yet (step 2 of 4, the hook): none of the {} images the loader mapped has the game's cheat input function (another build?). Still looking; see ghst-trainer.log.", "尚未就绪（第 2/4 步，挂接）：加载器映射的 {} 个映像中均无游戏秘籍输入函数（游戏版本不同？）。仍在查找；见 ghst-trainer.log。"),
    ("Not yet (step 3 of 4, the scan): looking for the game's code (scan {} of at most {}).", "尚未就绪（第 3/4 步，扫描）：正在查找游戏代码（第 {} 次扫描，最多 {} 次）。"),
    ("Not in this executable: the game's native {} was not found (the row may not work: pressing it calls nothing; see ghst-trainer.log).", "当前可执行文件不支持：未找到游戏原生函数 {}（此项可能无效：按下后不会调用任何功能；见 ghst-trainer.log）。"),
    ("Not in this executable: the title's native {} was not found.", "当前可执行文件不支持：未找到游戏原生函数 {}。"),
    ("Not in this executable: the game's native {} was not found.", "当前可执行文件不支持：未找到游戏原生函数 {}。"),
    ("Not in this executable: the title's ped spawn function {} was not found.", "当前可执行文件不支持：未找到游戏人物生成函数 {}。"),
    ("Not in this executable: the title's function that makes a script reference (ENTITY_MAKE_SCRIPT_REF) was not found.", "当前可执行文件不支持：未找到创建脚本引用的游戏函数 ENTITY_MAKE_SCRIPT_REF。"),
    ("Not in this executable: VIper's engine site {} was not found (VIper's sites are for the 1.0.2.1 build; see ghst-trainer.log).", "当前可执行文件不支持：未找到 VIper 引擎位置 {}（VIper 的位置适用于 1.0.2.1；见 ghst-trainer.log）。"),
    ("Not in this executable: VIper's engine site {} was not found.", "当前可执行文件不支持：未找到 VIper 引擎位置 {}。"),
    ("Not in this executable: VIper's {} site was not found.", "当前可执行文件不支持：未找到 VIper 的 {} 位置。"),
    ("native {}: not found in this executable", "原生函数 {}：在当前可执行文件中未找到"),
    ("native {}: at most {} arguments", "原生函数 {}：最多接受 {} 个参数"),
    ("VIper's engine site {} was not found", "未找到 VIper 引擎位置 {}"),
    ("Asked the title's vehicle spawn for {}.", "已请求游戏生成载具 {}。"),
    ("Asked to play as {}.", "已请求扮演 {}。"),
    ("Asked the title to set the player at {}.", "已请求游戏将玩家移至 {}。"),
    ("Asked the game for part {}.", "已请求游戏安装部件 {}。"),
    ("Asked the game for rims {}.", "已请求游戏安装轮圈 {}。"),
    ("Saved {}.", "已保存位置 {}。"),
    ("Asked for wanted level {}. Never wanted is on, so it is cleared again at once: turn Never wanted off first.", "已请求通缉等级 {}。“永不通缉”已开启，通缉会立即被清除；请先关闭“永不通缉”。"),
    ("Asked for wanted level {}.", "已请求通缉等级 {}。"),
    ("The title has no weather type named {} (it has {} types).", "游戏没有名为 {} 的天气类型（共有 {} 种）。"),
    ("Asked for Morning ({}:00).", "已请求早晨（{}:00）。"),
    ("Asked for Noon ({}:00).", "已请求中午（{}:00）。"),
    ("Asked for Evening ({}:00).", "已请求傍晚（{}:00）。"),
    ("Asked for Night ({}:00).", "已请求夜晚（{}:00）。"),
    ("Asked for {} ({}:00).", "已请求 {}（{}:00）。"),
    ("Asked for {}:00.", "已请求时间 {}:00。"),
    ("Money (ONLINE/RISKY): +${} asked for; every step is in ghst-trainer.log (money: lines).", "金钱（ONLINE/RISKY）：已请求增加 ${}；每个步骤均记录在 ghst-trainer.log 的 money: 记录中。"),
    ("BuckMe: {} asked for (bank: lines in ghst-trainer.log).", "BuckMe：已请求存入 {}（见 ghst-trainer.log 的 bank: 记录）。"),
    ("BuckMe: {} added; your account is at its limit now.", "BuckMe：已增加 {}；账户余额现已达上限。"),
    ("BuckMe: {} added.", "BuckMe：已增加 {}。"),
    ("Stock: asked to take off {} part(s) GHST added. Parts the game won't remove stay; untested.", "恢复原厂：已请求移除 GHST 添加的 {} 个部件。游戏不允许移除的部件将保留；未经测试。"),
    ("Unlocks: {} items opened. Open the shop again to see them.", "解锁：已解锁 {} 个项目。重新打开商店即可查看。"),
    ("Unlocks: {} opened, {} stayed locked.", "解锁：已解锁 {} 个项目，仍有 {} 个锁定。"),
    ("My cars: {} found, {} of a model GHST's list lacks; listed in ghst-trainer.log (garage: lines).", "我的车辆：找到 {} 辆，其中 {} 辆的模型未收录于 GHST 列表；详见 ghst-trainer.log 的 garage: 记录。"),
    ("My cars: {} found; listed in ghst-trainer.log (garage: lines).", "我的车辆：找到 {} 辆；详见 ghst-trainer.log 的 garage: 记录。"),
    ("Cleared {} of your spawned cars (the one you're in stays).", "已清除你生成的 {} 辆车（保留当前乘坐的车辆）。"),
    ("Cleared {} of your spawned cars.", "已清除你生成的 {} 辆车。"),
    ("No wallet limit: {} different wallet limit entries were found, not one; nothing written.", "钱包无上限：找到 {} 个不同的钱包上限条目，而非唯一条目；未写入任何内容。"),
    ("No wallet limit is already on: the wallet limit entry holds {}.", "钱包无上限已处于开启状态：钱包上限条目为 {}。"),
    ("No wallet limit is already off: the wallet limit entry holds {}.", "钱包无上限已处于关闭状态：钱包上限条目为 {}。"),
    ("the cash definition's limit table has {} entries, not 1 to {}", "现金定义的上限表有 {} 个条目，不在 1 至 {} 的范围内"),
    ("the wallet limit entry holds {}, neither ${} nor the raised value; left alone", "钱包上限条目为 {}，既不是 ${} 也不是提升后的值；未作更改"),
    ("the player already carries ${}, the raised wallet limit of ${}", "玩家已持有 ${}，已达提升后的钱包上限 ${}"),
    ("the player already carries ${}, the game's ${} cash limit; spend some first", "玩家已持有 ${}，已达游戏现金上限 ${}；请先消费一部分"),
    ("the game refused the reward (transaction {})", "游戏拒绝发放奖励（交易 {}）"),
    ("the game's function {} at +{} starts {}, not {}", "游戏函数 {} 位于 +{}，起始字节为 {}，而非 {}"),
    ("this executable's timestamp is {}, not 1.0.2.1's {}: the offsets are for 1.0.2.1 only", "此可执行文件的时间戳为 {}，不是 1.0.2.1 的 {}；这些偏移仅适用于 1.0.2.1"),
    ("the {} at +{} does not match KillianG's signature", "{} 位于 +{}，与 KillianG 的特征码不符"),
    ("the {} function at +{} is not a function's start: {}", "函数 {} 位于 +{}，但该处不是函数起点：{}"),
    ("the transaction value at +{} is not in a readable section", "位于 +{} 的交易值不在可读节中"),
    ("the request's table at +{} is not in a data section", "位于 +{} 的请求表不在数据节中"),
    ("Not switched: no living person (not a story character) within {} m.", "未切换角色：{} 米内没有存活的非剧情人物。"),
    ("Not switched: {} did not load in about 5 s.", "未切换角色：{} 未能在约 5 秒内加载。"),
    ("Not switched: {} is not available here.", "未切换角色：{} 在此处不可用。"),
    ("Not switched: {} is not in the world here.", "未切换角色：{} 当前不在游戏世界中。"),
    ("character: you already are {}", "角色：你已经是 {}"),
    ("character: you are {} now (Yourself to return)", "角色：你现在是 {}（选择“自己”返回）"),
    ("character: you are {} now", "角色：你现在是 {}"),
    ("character: requesting {} (waiting for the model to load)", "角色：正在请求 {}（等待模型加载）"),
    ("Boat not spawned: there is no open water within {} m of you. Go to the shore, a dock or onto the water, then try again.", "未生成船只：周围 {} 米内没有开阔水域。请到岸边、码头或水上重试。"),
    ("Companion not spawned: model {} did not load in {} updates (about 5 s).", "未生成同伴：模型 {} 未能在 {} 次更新内加载（约 5 秒）。"),
    ("clear area: removed {} vehicles and {} people (ambient only, within {} m)", "清理区域：已移除 {} 辆载具和 {} 个人物（仅限 {} 米内的环境实体）"),
    ("The world (ground or a building) at {} m", "世界场景（地面或建筑），距离 {} 米"),
    ("Entity {} at {} m", "实体 {}，距离 {} 米"),
    ("An entity at {} m", "一个实体，距离 {} 米"),
    ("skipped {} cutscene(s) (forced)", "已跳过 {} 段过场动画（强制）"),
    ("skipped {} cutscene(s)", "已跳过 {} 段过场动画"),
    ("money: status: wallet (cash) ${}, stash ${}, bank ${}, total ${}", "金钱状态：钱包（现金）${}，储藏金 ${}，银行 ${}，总计 ${}"),
    ("companion: requesting model {} (waiting for it to load)", "同伴：正在请求模型 {}（等待加载）"),
    ("relationship: pinned at {}/4", "关系等级：已固定为 {}/4"),
    ("criminal status: pinned at {}/4", "犯罪状态：已固定为 {}/4"),
    ("cheat {}: the title's table has {} cheats", "秘籍 {}：游戏秘籍表中共有 {} 项"),
    ("cheat {}: the table's entry is not code of the title", "秘籍 {}：秘籍表条目不是游戏代码"),
    ("cheat {} run by the title", "游戏已执行秘籍 {}"),
    ("time {} -> {}", "时间 {} -> {}"),
    ("weather {}: the title has {} types", "天气 {}：游戏共有 {} 种天气类型"),
    ("weather type {} forced (was {} -> {}), now {}", "已强制天气类型 {}（原为 {} -> {}），当前为 {}"),
    ("damage multipliers ({} types) set to {}", "伤害倍率（{} 种）已设为 {}"),
    ("the player set at ({}, {}, {}); now at {} in the world ({} as the ped keeps it)", "已将玩家移至（{}，{}，{}）；当前世界坐标 {}（人物实体记录为 {}）"),
    ("Position {} {} {}", "位置 {} {} {}"),
    ("Speed {} km/h ({} m/s)", "速度 {} 千米/时（{} 米/秒）"),
    ("Health {} / {}", "生命值 {} / {}"),
    ("Wanted level {} (most {})", "通缉等级 {}（最高 {}）"),
    ("{} game updates per second", "游戏每秒更新 {} 次"),
    ("wanted level already {}", "通缉等级已为 {}"),
    ("wanted level {} -> {} asked, now {}", "通缉等级 {} -> 已请求 {}，当前为 {}"),
    ("heal path natives: health {} -> {} (hp, most), {} vitals filled", "治疗途径：原生函数；生命值 {} -> {}（当前、上限），已补满 {} 项身体状态"),
    ("heal path cheat (fallback): {}; slot 2 handler +{} (same as MandyMenu's {}); health now {}", "治疗途径：备用秘籍；结果 {}；槽位 2 处理函数 +{}（与 MandyMenu 的 {} 相同）；当前生命值 {}"),
    ("heal path cheat (fallback): {}; slot 2 handler +{} (NOT MandyMenu's {}); health now {}", "治疗途径：备用秘籍；结果 {}；槽位 2 处理函数 +{}（不同于 MandyMenu 的 {}）；当前生命值 {}"),
    ("it is in {}, which is not code", "该位置位于 {}，并非代码节"),
    ("it is inside the function at +{}..+{}, not at its start", "该位置在函数 +{}..+{} 内部，而非函数起点"),
    ("no unwind entry starts there and it begins with {}, padding or a bare ret", "该位置没有展开条目起点，且以 {} 开始，属于填充或单独的 ret"),
    ("no unwind entry starts there and the byte before it ({}) is neither padding, a ret nor the end of an entry", "该位置没有展开条目起点，且前一字节（{}）既非填充、ret，也非条目末尾"),
    ("the game has no weapon {}", "游戏没有武器 {}"),
    ("the inventory did not take {} (already carried, or no slot)", "背包未接受 {}（已持有或没有空槽位）"),
    ("its position setter (+{}) is not one VIper knows", "位置设置函数（+{}）不在 VIper 已知列表中"),
    ("{}: {} argument slots given, it takes {}", "{}：提供了 {} 个参数槽位，需要 {} 个"),
    ("a toggle takes on or off, not {}", "开关需要 on 或 off，而非 {}"),
    ("{} is not a time of day", "{} 不是有效时间"),
    ("the vehicle found is not at the spawned car's place ({})", "找到的载具不在生成车辆的位置（{}）"),
    ("no script reference ({}); the vehicle was deleted again", "没有脚本引用（{}）；载具已删除"),
    ("skip checkpoint on fail: on: applied", "失败时跳过检查点：已开启并应用"),
    ("skip checkpoint on fail: off: applied", "失败时跳过检查点：已关闭并恢复"),
    ("skip checkpoint on fail: on: already set", "失败时跳过检查点：已处于开启状态"),
    ("skip checkpoint on fail: off: already set", "失败时跳过检查点：已处于关闭状态"),
    ("the game's native {} was not found, so nothing is removed", "未找到游戏原生函数 {}，因此未移除任何内容"),
    ("skip checkpoint on fail: off: not loaded (not in a mission)", "失败时跳过检查点：已关闭；尚未加载任务"),
];

/// Returns Chinese feedback for recognized messages; unknown text returns `None`.
pub fn translate(input: &str) -> Option<String> {
    translate_inner(input).map(Cow::into_owned)
}

fn translate_inner(input: &str) -> Option<Cow<'_, str>> {
    if let Some(&(_, translated)) = EXACT.iter().find(|&&(source, _)| source == input) {
        return Some(Cow::Borrowed(translated));
    }
    // Healing concatenates independently structured diagnostics.
    if (input.starts_with("heal path ") || input.starts_with("heal: "))
        && let Some((first, rest)) = input.split_once("; heal path ")
    {
        let first = translate_inner(first)?;
        let rest = translate_inner(&input[input.len() - rest.len() - "heal path ".len()..])?;
        return Some(Cow::Owned(format!("{first}；{rest}")));
    }
    if let Some((status, path)) = input.split_once("; path ")
        && status.starts_with("wanted level ")
    {
        let status = translate_inner(status)?;
        let mut out = format!("{status}；途径 ");
        for (i, step) in path.split(", then ").enumerate() {
            if i > 0 { out.push_str("，然后 "); }
            if step == "natives" {
                out.push_str("原生函数");
            } else {
                out.push_str(&translate_inner(step).unwrap_or(Cow::Borrowed(step)));
            }
        }
        return Some(Cow::Owned(out));
    }
    for &(source, chinese) in &[
        ("Not available yet (step 3 of 4, the scan): scan failed: {} (scan {} of {}; tried again every {} s).", "暂不可用（第 3/4 步，扫描）：扫描失败：{}（第 {} 次，共 {} 次；每 {} 秒重试）。"),
        ("Not available (step 3 of 4, the scan): scan failed: {} (gave up after {} scans; see ghst-trainer.log).", "不可用（第 3/4 步，扫描）：扫描失败：{}（{} 次扫描后已放弃；见 ghst-trainer.log）。"),
        ("no script reference ({}); the vehicle was deleted again", "没有脚本引用（{}）；载具已删除"),
        ("weapon {} with {} rounds, but it was not dropped: {}", "武器 {}，弹药 {} 发，但未掉落：{}"),
        ("weapon {} with {} rounds, but it was not equipped to drop ({})", "武器 {}，弹药 {} 发，但无法装备以掉落（{}）"),
        ("weapon {} with {} rounds, but it was not dropped ({})", "武器 {}，弹药 {} 发，但未掉落（{}）"),
        ("the {} function at +{} is not a function's start: {}", "函数 {} 位于 +{}，但该处不是函数起点：{}"),
    ] {
        if let Some(out) = render_fields(input, source, chinese, true) {
            return Some(Cow::Owned(out));
        }
    }
    // These wrappers contain another diagnostic, rather than a model or an id.
    for &(prefix, suffix, chinese_prefix, chinese_suffix) in &[
        ("Not available: ", " (see ghst-trainer.log).", "不可用：", "（见 ghst-trainer.log）。"),
        ("Not in this executable: ", ".", "当前可执行文件不支持：", "。"),
        ("Wallet & bank status: not in this executable: ", ".", "钱包与银行状态：当前可执行文件不支持：", "。"),
        ("the game's cheat update could not be hooked: ", "", "无法挂接游戏秘籍更新：", ""),
        ("Not switched back: ", "", "未切回角色：", ""),
        ("Not switched: ", "", "未切换角色：", ""),
        ("Money not added: ", ".", "未添加金钱：", "。"),
        ("No wallet limit: ", ".", "钱包无上限：", "。"),
        ("Unlocks don't work here: ", ".", "此处无法解锁：", "。"),
        ("the game's lists can't be read (", ")", "无法读取游戏列表（", "）"),
        ("Boat not spawned: the water near you could not be checked (", ").", "未生成船只：无法检查附近水域（", "）。"),
        ("Boat not spawned: it could not be moved onto the water (", ").", "未生成船只：无法移到水面上（", "）。"),
        ("tpveh: not teleported: ", ".", "载具未传送：", "。"),
        ("tpveh: not teleported: ", "", "载具未传送：", ""),
        ("tpveh: the vehicle could not be moved: ", "", "无法移动车辆：", ""),
        ("teleport: not done: ", "", "传送未完成：", ""),
        ("teleport: your boat could not be moved: ", "", "无法移动你的船只：", ""),
        ("neon off failed: ", "", "关闭霓虹灯失败：", ""),
        ("custom: ", "", "改装：", ""),
        ("natives not used (", ")", "未使用原生函数（", "）"),
        ("the title's function (fallback): ", "", "备用游戏函数：", ""),
        ("the wallet limit could not be lifted (", ")", "无法提高钱包上限（", "）"),
    ] {
        if let Some(reason) = input.strip_prefix(prefix).and_then(|s| s.strip_suffix(suffix)) {
            // Prefer a more specific complete template before a broad diagnostic wrapper.
            if let Some(translated) = template(input) {
                return Some(Cow::Owned(translated));
            }
            if let Some(translated) = diagnostic(input) {
                return Some(translated);
            }
            let reason = translate_inner(reason)
                .or_else(|| reason.strip_suffix('.').and_then(translate_inner).map(|s| Cow::Owned(format!("{s}。"))))
                .unwrap_or(Cow::Borrowed(reason));
            return Some(Cow::Owned(format!("{chinese_prefix}{reason}{chinese_suffix}")));
        }
    }
    if let Some(translated) = state_or_request(input) {
        return Some(translated);
    }
    if let Some(translated) = custom(input) {
        return Some(translated);
    }
    if let Some(translated) = template(input) {
        return Some(Cow::Owned(translated));
    }
    money(input)
        .or_else(|| garage(input))
        .or_else(|| diagnostic(input))
}

fn template(input: &str) -> Option<String> {
    for &(source, translated) in TEMPLATES {
        if let Some(out) = render(input, source, translated) {
            return Some(out);
        }
    }
    None
}

fn render(input: &str, source: &str, translated: &str) -> Option<String> {
    render_fields(input, source, translated, false)
}

fn render_fields(input: &str, source: &str, translated: &str, localize_fields: bool) -> Option<String> {
    let mut pieces = source.split("{}");
    let mut rest = input.strip_prefix(pieces.next()?)?;
    let mut fields = [""; 8];
    let mut count = 0;
    let mut pieces = pieces.peekable();
    while let Some(literal) = pieces.next() {
        let (field, remaining) = if pieces.peek().is_none() {
            (rest.strip_suffix(literal)?, "")
        } else {
            rest.split_once(literal)?
        };
        *fields.get_mut(count)? = field;
        count += 1;
        rest = remaining;
    }
    if !rest.is_empty() {
        return None;
    }
    let mut output = String::with_capacity(translated.len() + input.len().saturating_sub(source.len()));
    let mut parts = translated.split("{}");
    output.push_str(parts.next()?);
    for (i, part) in parts.enumerate() {
        let field = *fields.get(i).filter(|_| i < count)?;
        if localize_fields && let Some(text) = translate_inner(field) {
            output.push_str(&text);
        } else {
            output.push_str(field);
        }
        output.push_str(part);
    }
    Some(output)
}

fn state_or_request(input: &str) -> Option<Cow<'_, str>> {
    if let Some(weather) = input.strip_prefix("Asked for ").and_then(|s| s.strip_suffix('.')) {
        let weather = match weather {
            "Sunny" => "晴朗", "Clear" => "晴空", "Misty" => "薄雾", "Fog" => "雾",
            "Clouds" => "多云", "Overcast" => "阴天", "Dark overcast" => "浓重阴天",
            "Drizzle" => "毛毛雨", "Shower" => "阵雨", "Rain" => "下雨", "Thunder" => "雷雨",
            "Thunderstorm" => "雷暴", "Hurricane" => "飓风", "Hail" => "冰雹", "Sandstorm" => "沙尘暴",
            "Extra sunny" => "艳阳天", "Foggy" => "浓雾", "Smog" => "雾霾", "Windy" => "大风",
            _ => return None,
        };
        return Some(Cow::Owned(format!("已请求天气：{weather}。")));
    }
    for &(prefix, chinese) in &[
        ("Asked the title: ", "已请求游戏："),
        ("Asked the game: ", "已请求游戏："),
    ] {
        if let Some(request) = input.strip_prefix(prefix).and_then(|s| s.strip_suffix('.')) {
            let (id, state) = request.strip_suffix(" on").map(|id| (id, "：开启"))
                .or_else(|| request.strip_suffix(" off").map(|id| (id, "：关闭")))
                .unwrap_or((request, ""));
            return Some(Cow::Owned(format!("{chinese}{id}{state}。")));
        }
    }
    for &(source, chinese) in &[
        ("Keep them unlocked ", "保持解锁"), ("Infinite fuel ", "无限燃油"),
        ("Health regen ", "生命恢复"), ("Speedometer ", "速度计"), ("Neon ", "霓虹灯"),
    ] {
        if let Some(state) = input.strip_prefix(source).and_then(|s| s.strip_suffix('.')) {
            let state = match state { "on" => "已开启", "off" => "已关闭", _ => continue };
            return Some(Cow::Owned(format!("{chinese}{state}。")));
        }
    }
    for &(source, chinese) in &[
        ("ONLINE/RISKY, off: ", "ONLINE/RISKY，已关闭："),
        ("Off: ", "已关闭："),
    ] {
        if input.strip_prefix(source) == Some("money = no is set under [risky] in ghst-trainer.ini; remove it or set money = yes to allow it (story mode only; it changes your save).") {
            return Some(Cow::Owned(format!("{chinese}ghst-trainer.ini 的 [risky] 中设置了 money = no；删除此项或改为 money = yes 即可允许（仅限故事模式；会修改存档）。")));
        }
    }
    None
}

fn money(input: &str) -> Option<Cow<'_, str>> {
    let text = input.strip_prefix("Money: ")?;
    if text == "stopped: the balance does not read" {
        return Some(Cow::Borrowed("金钱：已停止，无法读取余额"));
    }
    for &(source, chinese) in &[
        ("stopped: the player changed; ${} of ${} not added", "金钱：已停止，玩家已切换；尚有 ${} 未添加，总额 ${}"),
        ("stopped at the ${} cash limit; balance ${}, ${} not added", "金钱：已达现金上限 ${} 并停止；余额 ${}，尚有 ${} 未添加"),
        ("${} added; balance ${}", "金钱：已增加 ${}；余额 ${}"),
        ("stopped: the balance is ${}, at the ${} cash limit (${} was expected)", "金钱：已停止；余额 ${}，已达现金上限 ${}（预期为 ${}）"),
        ("not confirmed: the balance is ${}, ${} was expected; stopped", "金钱：未能确认；余额 ${}，预期为 ${}；已停止"),
    ] {
        if let Some(out) = render(text, source, chinese) { return Some(Cow::Owned(out)); }
    }
    if let Some((reason, amount)) = text.strip_prefix("stopped: ").and_then(|s| s.rsplit_once("; $"))
        && let Some(amount) = amount.strip_suffix(" not added")
    {
        let reason = translate_inner(reason).unwrap_or(Cow::Borrowed(reason));
        return Some(Cow::Owned(format!("金钱：已停止；{reason}；尚有 ${amount} 未添加")));
    }
    None
}

fn garage(input: &str) -> Option<Cow<'_, str>> {
    let text = input.strip_prefix("My cars: ")?.strip_suffix('.')?;
    let (counts, tail) = text.split_once(" brought around you")?;
    let (put, asked) = counts.split_once(" of ")?;
    let (tail, missed) = tail.split_once("; not made: ").map_or((tail, None), |(a, b)| (a, Some(b)));
    let mut out = format!("我的车辆：已将 {put}/{asked} 辆调到周围");
    if tail == ", each linked to its garage record" {
        out.push_str("，每辆均已关联车库记录");
    } else if let Some(linked) = tail.strip_prefix("; ").and_then(|s| s.strip_suffix(" linked to their garage record, the rest are the same models")) {
        out.push_str(&format!("；其中 {linked} 辆已关联车库记录，其余为相同模型的车辆"));
    } else if !tail.is_empty() { return None; }
    if let Some(missed) = missed { out.push_str(&format!("；未能生成：{missed}")); }
    out.push('。');
    Some(Cow::Owned(out))
}

fn custom(input: &str) -> Option<Cow<'_, str>> {
    let (label, rest) = input.split_once(": ")?;
    let chinese = match label {
        "Livery" => "涂装", "Body parts" => "车身部件", "Plates" => "车牌", "Horn" => "喇叭",
        "Siren" => "警笛", "Light colour" => "车灯颜色", "Tires" => "轮胎", "Spoiler" => "扰流板",
        "Bumpers" => "保险杠", "Hood" => "引擎盖", "Side skirts" => "侧裙", "Exhaust" => "排气",
        "Roof" => "车顶", "Interior" => "内饰", "Seats" => "座椅", "Tail light tint" => "尾灯色调",
        "Pearlescent" => "珠光色", _ => return None,
    };
    if rest == "asked for the next part for this vehicle." {
        return Some(Cow::Owned(format!("{chinese}：已请求此载具的下一个部件。")));
    }
    if let Some(part) = rest.strip_suffix("; untested, may not work.") {
        return Some(Cow::Owned(format!("{chinese}：{part}；未经测试，可能无效。")));
    }
    if let Some(reason) = rest.strip_suffix('.') {
        return Some(Cow::Owned(format!("{chinese}：{}。", translate_inner(reason)?)));
    }
    None
}

fn diagnostic(input: &str) -> Option<Cow<'_, str>> {
    for &(source, chinese) in &[
        ("{} pool is not there", "{} 实体池不存在"),
        ("Not available yet (step 3 of 4, the scan): scan failed: {} (scan {} of {}; tried again every {} s).", "暂不可用（第 3/4 步，扫描）：扫描失败：{}（第 {} 次，共 {} 次；每 {} 秒重试）。"),
        ("Not available (step 3 of 4, the scan): scan failed: {} (gave up after {} scans; see ghst-trainer.log).", "不可用（第 3/4 步，扫描）：扫描失败：{}（{} 次扫描后已放弃；见 ghst-trainer.log）。"),
        ("the game's cheat update could not be hooked: {}", "无法挂接游戏秘籍更新：{}"),
        ("the {} function at +{}: {}; {}", "函数 {} 位于 +{}：{}；{}"),
        ("the game's function {} at +{} starts {}, not {}", "游戏函数 {} 位于 +{}，起始字节为 {}，而非 {}"),
        ("tpveh: not teleported: no waypoint ({}). Put one on the map first.", "载具未传送：没有航点（{}）。请先在地图上设置航点。"),
        ("the vehicle the game gave is not within {} m of you (or its place did not read: {})", "游戏提供的载具不在你周围 {} 米内（或无法读取其位置：{}）"),
        ("you're not the driver (the driver is {}, you are {}); only the driver takes the vehicle along", "你不是驾驶员（驾驶员为 {}，你为 {}）；只有驾驶员能带着载具传送"),
        ("the title's vehicle spawn was not found ({} cheats of its form)", "未找到游戏载具生成函数（找到 {} 个此形式的秘籍）"),
        ("the game refused the {} statistic", "游戏拒绝修改 {} 统计值"),
        ("the spawned vehicle's position did not read ({})", "无法读取生成载具的位置（{}）"),
    ] {
        if let Some(out) = render(input, source, chinese) { return Some(Cow::Owned(out)); }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::translate;

    #[test]
    fn identifiers_and_names_are_never_word_replaced() {
        assert_eq!(translate("Asked the title: vehicle.power on.").as_deref(), Some("已请求游戏：vehicle.power：开启。"));
        assert_eq!(translate("Asked the title's vehicle spawn for weapons_on_time." ).as_deref(), Some("已请求游戏生成载具 weapons_on_time。"));
        assert_eq!(translate("Asked to play as Mandy (a_f_y_models).").as_deref(), Some("已请求扮演 Mandy (a_f_y_models)。"));
        for text in ["unknown models feedback", "weapons", "Mandy", "May not work here: mystery", "feedback from a future version"] {
            assert!(translate(text).is_none(), "{text}");
        }
    }

    #[test]
    fn wallet_balances_and_nested_errors_keep_values() {
        let translated: Option<String> = translate("money: status: wallet (cash) $1234, stash $-5, bank $9999, total $11228");
        assert_eq!(translated.as_deref(), Some("金钱状态：钱包（现金）$1234，储藏金 $-5，银行 $9999，总计 $11228"));
        assert_eq!(translate("Wallet & bank status: not in this executable: the balance does not read.").as_deref(), Some("钱包与银行状态：当前可执行文件不支持：无法读取余额。"));
        assert_eq!(translate("tpveh: not teleported: you are in a train, and trains stay on their tracks.").as_deref(), Some("载具未传送：你在火车内；火车只能沿轨道行驶。"));
        assert_eq!(translate("weapon 0x12345678 with 200 rounds, but it was not dropped: there is no player").as_deref(), Some("武器 0x12345678，弹药 200 发，但未掉落：玩家尚未出现"));
        assert_eq!(translate("wanted level Some(2) -> 0 asked, now Some(0); path natives not used (there is no player), then the title's function (fallback): Ok(())").as_deref(), Some("通缉等级 Some(2) -> 已请求 0，当前为 Some(0)；途径 未使用原生函数（玩家尚未出现），然后 备用游戏函数：Ok(())"));
        assert!(translate("未来版本 feedback 🙂").is_none());
    }

    #[test]
    fn keeps_diagnostic_values_and_garage_failure_names() {
        assert_eq!(translate("Health 73 / 100").as_deref(), Some("生命值 73 / 100"));
        assert_eq!(translate("wanted level Some(2) -> 0 asked, now Some(0); path natives").as_deref(), Some("通缉等级 Some(2) -> 已请求 0，当前为 Some(0)；途径 原生函数"));
        assert_eq!(translate("Asked for Rain.").as_deref(), Some("已请求天气：下雨。"));
        assert_eq!(translate("money: status: wallet (cash) $1, stash $2, bank $3, total $6").as_deref(), Some("金钱状态：钱包（现金）$1，储藏金 $2，银行 $3，总计 $6"));
        assert_eq!(translate("Not switched: get out of the vehicle first.").as_deref(), Some("未切换角色：请先离开载具。"));
        assert_eq!(translate("Not switched: there is no player.").as_deref(), Some("未切换角色：玩家尚未出现。"));
        assert_eq!(translate("tpveh: not teleported: no waypoint (not read). Put one on the map first.").as_deref(), Some("载具未传送：没有航点（not read）。请先在地图上设置航点。"));
        assert_eq!(translate("heal path natives: health Some((3, 100)) -> Some((100, 100)) (hp, most), 6 vitals filled; heal path cheat (fallback): Ok(\"cheat 2 run by the title\"); slot 2 handler +Some(123) (same as MandyMenu's 0x123); health now Some((100, 100))").as_deref(), Some("治疗途径：原生函数；生命值 Some((3, 100)) -> Some((100, 100))（当前、上限），已补满 6 项身体状态；治疗途径：备用秘籍；结果 Ok(\"cheat 2 run by the title\")；槽位 2 处理函数 +Some(123)（与 MandyMenu 的 0x123 相同）；当前生命值 Some((100, 100))"));
        assert_eq!(translate("My cars: 2 of 3 brought around you; 1 linked to their garage record, the rest are the same models; not made: Dodo, Sea Sparrow.").as_deref(), Some("我的车辆：已将 2/3 辆调到周围；其中 1 辆已关联车库记录，其余为相同模型的车辆；未能生成：Dodo, Sea Sparrow。"));
        assert_eq!(translate("Money: $500 added; balance $1500").as_deref(), Some("金钱：已增加 $500；余额 $1500"));
        assert_eq!(translate("Not in this executable: the game's native SET_ENTITY_COORDS was not found (the row may not work: pressing it calls nothing; see ghst-trainer.log).").as_deref(), Some("当前可执行文件不支持：未找到游戏原生函数 SET_ENTITY_COORDS（此项可能无效：按下后不会调用任何功能；见 ghst-trainer.log）。"));
    }
}
