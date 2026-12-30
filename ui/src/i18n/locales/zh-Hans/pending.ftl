# The Library's pending changes (S9), foreign files (F9, D11), gameinfo.gi (D10) and updates (D5).
library-close = 关闭
library-apply = 应用
library-apply-profile = 应用“{ $name }”
library-discard-all = 全部放弃
library-discarded = 已放弃更改
library-bring-back = 恢复
library-keep = 保留“{ $name }”
library-keep-applied = 保留已应用的更改
library-undo-this = 撤销此更改
library-undo-all = 全部撤销
library-close-to-apply = 关闭 Deadlock 以应用更改
library-play-applies = 按“开始游戏”也会应用
library-applied-title = 更改已应用
library-nothing-pending = 没有待应用的更改
library-all-in-game = 配置方案“{ $name }”中的所有内容都已在游戏中。
library-running-sub = Deadlock 正在运行，Windows 会锁定它的文件。这些更改会在你关闭游戏后应用。
library-waiting-sub = 这些更改还不在游戏文件夹中。请立即应用，或按“开始游戏”。
library-switch-sub = 切换配置方案会一次更改很多文件，因此会等你确认。在这里应用，或按“开始游戏”来应用它并启动游戏。
library-applied-sub = Deadlock 已于 { $time } 关闭，你在游戏运行期间做的 { $count } 项更改已应用。在你做出下一次更改之前，都可以撤销。
library-undoing-sub = 你撤销了 { $time } 应用的 { $count } 项更改，而 Deadlock 又在运行了。撤销会在你关闭游戏后应用。
library-group-enable = 启用 · { $count }
library-group-disable = 停用 · { $count }
library-group-order = 顺序 · { $count }
library-group-variant = 变体 · { $count }
library-group-version = 版本 · { $count }
library-group-switch = 切换配置方案 · { $count }
library-group-undo = 撤销 { $time } 应用的 { $count } 项更改
library-change-on = 关 → 开
library-change-off = 开 → 关
library-change-above = 移到 { $name } 之上
library-change-above-wins = 已移到 { $name } 之上，现在在冲突中优先
library-change-below = 移到 { $name } 之下
library-switch-what-happens = { $on } 个模组将启用 · { $off } 个将停用
library-what-happens = 游戏文件夹中会发生什么
library-folder-summary = 添加 { $added } 个文件 · 移除 { $removed } 个 · 重新编号 { $renumbered } 个

## Foreign files
library-foreign-title = 模组文件夹中的其他文件
library-foreign-note = 这些不是 deadloader 添加的。除非你另作选择，deadloader 不会动它们。
library-collapse = 折叠
library-expand = 展开
library-take = 添加到库
library-leave = 保持原样
library-left = 已保持原样
library-foreign-open = 打开 { $name } 所在的文件夹
library-foreign-vpk = VPK，{ $count } 个文件
library-foreign-vpk-hero = VPK，{ $count } 个文件，看起来是 { $hero } 的皮肤
library-foreign-unreadable = deadloader 无法读取的模组文件
library-foreign-replaced = 替换了 deadloader 所添加文件的文件
library-foreign-dmm = Deadlock Mod Manager 的设置文件
library-foreign-other = 不是模组的文件
library-foreign-folder = 文件夹，{ $count } 个文件，没有模组
library-foreign-meta = { $size } · 添加于 { $date }
library-taken = { $name } 现已在你的库中

## D11
library-d11-title = 将 { $name } 添加到你的库？
library-d11-lead = deadloader 将：
library-d11-step-copy = 把它作为本地模组复制到你的库中（{ $size }），
library-d11-step-replace = 用它自己链接的副本替换游戏文件夹中的文件，
library-d11-step-enable = 在配置方案“{ $profile }”中启用它，放在列表末尾。
library-d11-name = 在库中的名称
library-d11-hint = 库中会保留原文件的完整副本。
library-d11-suggested = { $file }（{ $hero } 皮肤）

## D10
library-d10-title = 其他程序修改了 gameinfo.gi
library-d10-what = 另一个程序（通常是 Deadlock Mod Manager）修改了 gameinfo.gi。deadloader 不会覆盖其他程序的更改，因此在该文件恢复之前，你的模组不会被加载。
library-d10-do = 让 Steam 恢复原始文件（验证游戏文件完整性）。之后 deadloader 会添加它的那几行并通知你。
library-d10-diff = 显示差异
library-d10-expected = 预期内容（原始文件 + deadloader 的那几行）
library-d10-found = 当前内容
library-d10-diff-note = 高亮部分：deadloader 添加的行，以及其他程序添加的行。
library-d10-help = 这个文件是什么？
library-d10-help-text = gameinfo.gi 告诉 Deadlock 要加载哪些文件夹。模组管理器会添加几行，让游戏从模组文件夹加载模组。游戏更新会重置该文件。只要该文件是原始文件，deadloader 就会自行修复。
library-d10-wait-title = Steam 正在验证 Deadlock 的文件
library-d10-wait-text = Steam 完成后，请回到 deadloader。它会自行重新检查该文件。你也可以现在检查。
library-d10-fixed = gameinfo.gi 已设置好。模组会重新加载
library-d10-fixed-text = Steam 已恢复原始文件，deadloader 已添加自己的那几行。详情见“活动 → 文件”。
library-open-file = 打开文件
library-not-now = 暂不
library-verify-steam = 在 Steam 中验证游戏文件
library-check-again = 重新检查
library-show-differences = 显示差异

## D5
library-update = 更新
library-update-on-gb = GameBanana 上有更新的版本。
library-later = 稍后
library-d5-title = 更新 { $name }？
library-d5-installed = 已安装
library-d5-new = GameBanana 上的新版本
library-d5-downloaded = 已下载
library-d5-arrived = 已在库中，尚未使用
library-d5-new-meta = 更新于 { $date } · 需下载 { $size }
library-d5-download = 需下载 { $size }
library-d5-changed = 新版本的文件组成不同。deadloader 的对应方式如下：
library-d5-same = 这些文件将被其新版本替换：
library-d5-map-text = deadloader 无法判断每个文件分别由哪个新文件替换。请为每个文件选择新文件，或保留旧文件。
library-d5-map-label = 文件对应关系
library-d5-col-old = 已安装的文件
library-d5-col-new = 新文件
library-d5-pick = { $file } 的新文件
library-d5-choose = 选择…
library-d5-keep = 保留旧文件
library-d5-tag-replaces = 替换
library-d5-tag-same = 同名
library-d5-tag-new = 新文件 · 在模组页面上
library-d5-profiles = 所有使用 { $old } 的配置方案都会改用 { $new }。{ $old } 会保留在库中，你可以在模组详情中切换回去。
library-d5-install = 安装更新
library-d5-confirm-map = 使用这些文件
library-update-downloading = 正在下载 { $name } 的更新。下载完成后会安装。
library-updated = 已更新 { $name }
library-updated-text = 在所有使用旧版本的配置方案中生效。旧版本会保留，你可以在模组详情中切换回去。
library-update-already = 此更新已安装

## N12: the changes applied when Deadlock was closed, each in a few words
library-n12-on = { $name }：开
library-n12-off = { $name }：关
library-n12-above = { $name }：移到 { $other } 之上
library-n12-below = { $name }：移到 { $other } 之下
library-n12-switched = { $name }：切换为 { $to }
library-n12-files = { $name }：文件已更改

## S9: the file list of a pending apply
library-show-file-list = 显示文件列表
library-hide-file-list = 隐藏文件列表
library-file-list = 游戏文件夹中的文件
library-files-added = 添加 · { $count }
library-files-removed = 移除 · { $count }
library-files-renumbered = 重新编号 · { $count }
