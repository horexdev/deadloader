## Notifications

n1 = Deadlock 已更新。模组已重新生效
    .why = 每次游戏更新都会关闭模组。deadloader 已重新开启它们。
n2 = 已安装并启用 { $name }
n3 = 有 { $count } 个模组更新可用
n4 = Deadlock 正在运行
    .why = 你的更改会在关闭游戏后应用。
    .pending = { $count } 项更改待应用
n5 =
    { $reason ->
        [completed] 一项被中断的更改已完成
       *[undone] 一项被中断的更改已撤销。你的游戏文件夹保持原样
    }
n6 = 模组文件夹中有 { $count } 个文件不是 deadloader 添加的
n7 =
    { $when ->
        [today] 离线。正在显示 { $saved } 保存的目录
       *[earlier] 离线。正在显示 { $saved } 保存的目录
    }
    .why = 恢复联网后，下载会继续。
n8 = 已应用配置方案“{ $name }”。已启用 { $count } 个模组
n9 = deadloader { $version } 已可用
n10 = 本地模式已开启
    .why = 目录已关闭，deadloader 不会联网。
n11 = deadloader 和 Deadlock 位于不同的驱动器上，因此模组会被复制
    .why = 这会多占用 { $size } 磁盘空间。
n12 = Deadlock 已关闭。已应用 { $count } 项更改

## Errors: what happened, why, what to do

e1 = deadloader 无法保存其数据。
    .why =
        { $reason ->
            [access_denied] Windows 不允许在 deadloader.exe 所在的文件夹中保存文件，例如 Program Files 内。
            [in_use] 另一个程序（通常是杀毒软件）打开了 deadloader 的某个文件。
           *[other] { "" }
        }
    .todo =
        { $reason ->
            [in_use] 请关闭其他程序后重试。
           *[other] 请将 deadloader 文件夹移动到你可以保存文件的位置，例如 D:\Games\deadloader。
        }
e2 =
    { $reason ->
        [steam] Steam 没有打开。
       *[other] 未找到 Deadlock。
    }
    .why =
        { $reason ->
            [steam] 这台电脑上可能没有安装 Steam。
           *[other] 未安装 Steam 或 Deadlock，或者游戏文件夹已被移动。
        }
    .todo =
        { $reason ->
            [steam] 请自行打开 Steam，并在那里继续。
           *[other] 请自行选择游戏文件夹。
        }
e3 = 另一个程序更改了游戏文件 gameinfo.gi。
    .why = 在文件恢复原样之前，模组不会加载。Deadlock Mod Manager 经常会更改它。
    .todo = 请在 Steam 中验证游戏文件的完整性，其余的交给 deadloader。
e4 = 无法显示目录。
    .why = 你的库和配置方案仍可正常使用。
    .todo = 请检查 deadloader 是否有更新，或稍后重试。
e5 = GameBanana 目前出了点问题。
    .todo =
        { $wait ->
            [seconds] deadloader 将在 { $retry_in_s } 秒后重试。
           *[later] deadloader 稍后会重试。
        }
e6 =
    { $reason ->
        [local_mode] 本地模式已开启，因此 deadloader 不会联网。
        [download] 模组未能下载。
       *[other] deadloader 无法连接。
    }
    .todo =
        { $reason ->
            [local_mode] 请在“设置”中开启目录以下载模组。
           *[other] 请检查网络连接，然后重试。
        }
e7 = 下载的文件已损坏。
    .todo = 请重新下载。
e8 =
    { $reason ->
        [not_a_vpk] 模组文件已损坏。
       *[damaged] 无法解压压缩包。
    }
    .why =
        { $reason ->
            [not_an_archive] 该文件不是 ZIP、7z 或 RAR 压缩包。
            [encrypted] 它有密码保护。
            [unsupported] deadloader 打不开这种压缩包。
            [not_a_vpk] deadloader 无法读取 { $entry }。
           *[damaged] 它似乎已损坏。
        }
    .todo =
        { $reason ->
            [encrypted] 请自行解压，然后用“从电脑添加”添加 .vpk 文件。
            [unsupported] 请自行解压，然后用“从电脑添加”添加 .vpk 文件。
           *[damaged] 请尝试该模组的其他文件，或告诉作者。
        }
e9 =
    { $reason ->
        [ratio] 这个压缩包可能有危险。
       *[other] 压缩包太大。
    }
    .why =
        { $reason ->
            [too_large]
                { $measured ->
                    [yes] 解压后将达到 { $unpacked }。上限为 { $limit }。
                   *[no] 解压后超过 { $limit }。
                }
            [too_many_files] 其中包含 { $found } 个模组文件。上限为 { $limit } 个。
            [ratio] { $entry } 的打包方式常见于有害的压缩包。
            [memory] { "" }
           *[other] { "" }
        }
    .todo =
        { $reason ->
            [memory] 请尝试该模组的其他文件。
            [ratio] 只有在你信任其来源时才安装它。然后在“设置 → 高级”中提高上限。
           *[other] 如果你信任它，请在“设置 → 下载”中提高上限。
        }
e10 = 此压缩包中没有模组文件。
    .why =
        { $listing ->
            [files] 其中没有 .vpk 文件，只有 { $contents }。
           *[empty] 压缩包是空的。
        }
    .todo = 请尝试该模组的其他文件。deadloader 只能安装 .vpk 模组文件。
e11 = deadloader 无法解压这个 RAR 压缩包。
    .todo = 请安装 7-Zip（免费）后重试。已下载的文件会保留。
e12 = 磁盘空间不足。
    .why =
        { $reason ->
            [space] 需要 { $needed }，但只有 { $available } 可用。
           *[full] 磁盘已满。
        }
    .todo = 请释放一些空间或在“库”中删除旧版本的模组，然后重试。
e13 = Deadlock 正在运行，无法应用更改。
    .todo = 请关闭 Deadlock。deadloader 会在关闭后立即应用更改。
e14 = 库中的某个模组文件丢失或已损坏。
    .todo = 请删除该模组，然后重新安装。
e15 = 无法打开链接。
    .why = Windows 中未设置默认浏览器。
    .todo = 请复制链接并自行打开。
e16 =
    { $reason ->
        [bad_address] GameBanana 给出的地址无法使用。
       *[not_listed]
            { $site ->
                [named] deadloader 没有连接陌生的网站 { $host }。
               *[unnamed] deadloader 没有连接一个陌生的网站。
            }
    }
    .todo =
        { $reason ->
            [bad_address] 请稍后重试。
           *[not_listed] 如果你信任该网站，请在“设置 → 高级”中允许它。
        }
e17 = 无法导入配置方案。
    .why =
        { $reason ->
            [newer] 它由更新版本的 deadloader 创建。
            [unreadable] 无法读取该文件。它可能已被移动、删除，或正被其他程序打开。
           *[not_a_profile] 此文件不是 deadloader 配置方案。
        }
    .todo =
        { $reason ->
            [newer] 请更新 deadloader，然后重新导入配置方案。
            [unreadable] 请确认该文件仍然存在且未被其他程序打开，然后重试。
           *[not_a_profile] 请确认你选择的文件是否正确。
        }
e18 = 无法更改游戏文件夹中的文件。
    .why =
        { $reason ->
            [access_denied] Windows 拒绝访问游戏文件夹。
            [in_use] 某个文件正被其他程序使用，例如杀毒软件或其他模组管理器。
           *[other] { "" }
        }
    .todo = 请关闭其他程序后重试。
e19 = 无法加载图片。
    .todo = 请稍后重试。
e20 = 启用的模组过多。
    .why = 游戏还能加载 { $free } 个模组文件。此配置方案需要 { $wanted } 个。
    .todo = 请停用部分模组或少选一些附加内容。
e21 = 名为“{ $name }”的配置方案已存在。
    .why = 名称不区分大小写，因此“Main”和“main”是同一个名称。
    .todo = 请换一个名称。
e22 = “{ $name }”不能用作配置方案名称。
    .todo = 请换一个名称，不要以句点结尾，也不要包含 \ / : * ? " < > |。
e23 =
    { $kind ->
        [settings] deadloader 无法读取你的设置。
        [manifest] deadloader 无法读取你的库。
       *[other] deadloader 无法读取自己的文件 { $file }。
    }
    .why =
        { $reason ->
            [newer] 该文件由更新版本的 deadloader 保存。
           *[damaged] 文件 { $file } 已损坏。
        }
    .todo =
        { $reason ->
            [newer] 请更新 deadloader。
           *[damaged]
                { $kind ->
                    [settings] 暂时使用默认设置。该文件保持不变。
                    [manifest] 如果 deadloader-data 文件夹中有 manifest.json.bak，请关闭 deadloader，删除 manifest.json，然后将 .bak 文件重命名为 manifest.json。
                   *[other] 如果有备份，请从备份中恢复该文件。
                }
        }
e24 = 该文件已不在 GameBanana 上。
    .why = 作者已将其删除或替换。
    .todo = 请打开模组页面选择其他文件，或检查该模组是否有更新。
e25 = GameBanana 那边出了问题。
    .todo = 请稍后重试。如果问题持续出现，请在 deadloader 的 GitHub 页面上报告。
e26 = 无法修复此皮肤的镜头。
    .todo = 如果模组有新版本，请更新，否则就让它保持关闭。原文件没有变化。
e27 = 模组未能下载。
    .why = 该文件目前在 GameBanana 上不可用。
    .todo = 请稍后重试，或在模组页面选择其他文件。
internal = deadloader 出了点问题。
    .todo = 请重试。如果问题持续出现，请报告并附上“详细信息”中的日志条目。

## Buttons named in the texts above

action-retry = 重试
action-open-release-page = 打开发布页面

## Shared pieces

log-entry = 日志条目 { $id }
list-more = 另外 { $count } 个

## Sizes, labelled like Windows Explorer labels them

size-bytes = { $count } 字节
size-kb = { $value } KB
size-mb = { $value } MB
size-gb = { $value } GB
size-tb = { $value } TB
