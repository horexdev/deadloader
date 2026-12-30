## Notifications

n1 = Deadlock 已更新。模组已重新生效
    .why = 更新移除了 gameinfo.gi 中加载模组的那几行。deadloader 已重新添加它们。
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
           *[other] Windows 无法在 deadloader.exe 所在的文件夹中保存文件。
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
            [steam] 未安装 Steam，或 Windows 不知道如何打开 Steam 链接。
           *[other] 未安装 Steam 或 Deadlock，或者游戏文件夹已被移动。
        }
    .todo =
        { $reason ->
            [steam] 请自行打开 Steam，并在那里继续。
           *[other] 请自行选择游戏文件夹。
        }
e3 = 其他程序修改了 gameinfo.gi。
    .why = 该文件与原始文件不一致。通常是 Deadlock Mod Manager 造成的。deadloader 不会覆盖其他程序所做的更改。
    .todo = 请在 Steam 中验证游戏文件的完整性。之后 deadloader 会添加它的那几行。
e4 = 目录不可用。
    .why = GameBanana 更改了其目录的工作方式，此版本的 deadloader 无法读取。你的库和配置方案仍可使用。
    .todo = 请检查 deadloader 是否有更新，或稍后重试。
e5 = GameBanana 繁忙。
    .why =
        { $reason ->
            [rate_limited] 短时间内请求过多。
            [server] GameBanana 服务器报告了错误。
            [not_working] GameBanana 目前运行不正常。
           *[other] 请求过多或服务器出错。
        }
    .todo =
        { $wait ->
            [seconds] deadloader 将在 { $retry_in_s } 秒后重试。
           *[later] deadloader 稍后会重试。
        }
e6 =
    { $reason ->
        [gave_up] 模组未能下载。
       *[other] 下载失败。
    }
    .why =
        { $reason ->
            [local_mode] 本地模式已开启，deadloader 不会联网。
            [dns] 未找到下载服务器的地址。
            [connect] deadloader 无法连接到下载服务器。
            [tls] 无法与下载服务器建立安全连接。
            [timeout] 服务器响应超时。
            [connection_lost] 连接已断开。
            [http_status] 服务器返回了错误（HTTP { $status }）。
            [gave_up] { "" }
           *[other] 下载已中断。
        }
    .todo =
        { $reason ->
            [local_mode] 请在“设置”中开启目录以下载模组。
            [gave_up] 请检查网络连接，然后重试。
           *[other] 下载会从中断处继续。
        }
e7 = 下载的文件已损坏。
    .why =
        { $reason ->
            [size] 其大小与 GameBanana 上列出的不一致。
           *[checksum] 其校验和与 GameBanana 上列出的不一致。
        }
    .todo = 请重新下载。
e8 = 无法解压该压缩包。
    .why =
        { $reason ->
            [not_an_archive] 该文件不是 ZIP、7z 或 RAR 压缩包。下载可能不完整。
            [damaged] 压缩包已损坏。
            [encrypted] 压缩包受密码保护。
            [unsupported] 它使用了 deadloader 无法读取的压缩方式。
            [not_a_vpk] { $entry } 不是有效的 .vpk 文件。
           *[other] 它已损坏或使用了不支持的格式。
        }
    .todo = 请尝试该模组的其他文件，或向作者报告此问题。
e9 = 压缩包过大，无法安全解压。
    .why =
        { $reason ->
            [too_large]
                { $measured ->
                    [yes] 解压后将达到 { $unpacked }。上限为 { $limit }。
                   *[no] 解压后超过 { $limit }。
                }
            [too_many_files] 其中包含 { $found } 个模组文件。上限为 { $limit } 个。
            [ratio] { $entry } 的压缩比超过 { $limit } 倍，这是恶意压缩包的典型特征。
            [memory] 解压需要 { $needed } 内存。上限为 { $limit }。
           *[other] 它超出了压缩包的某项安全限制。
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
e11 = 无法在此电脑上解压 RAR 压缩包。
    .why = Windows 自带的工具无法读取此 RAR，并且未找到 7-Zip 或 WinRAR。
    .todo = 请安装 7-Zip（免费）后重试。已下载的文件会保留。
e12 = 磁盘空间不足。
    .why =
        { $reason ->
            [space] 需要 { $needed }，但只有 { $available } 可用。
           *[full] 磁盘已满。
        }
    .todo = 请释放一些空间或在“库”中删除旧版本的模组，然后重试。
e13 = Deadlock 正在运行，无法应用更改。
    .why = 游戏运行时，Windows 会锁定游戏文件。
    .todo = 请关闭 Deadlock。deadloader 会在关闭后立即应用更改。
e14 = 库中的某个模组文件丢失或已损坏。
    .why = 它在 deadloader 之外被修改或删除。
    .todo = 请删除该模组，然后重新安装。
e15 = 无法打开链接。
    .why = Windows 中未设置默认浏览器。
    .todo = 请复制链接并自行打开。
e16 = 请求已被阻止。
    .why =
        { $reason ->
            [not_https] 服务器重定向到了不使用 HTTPS 的地址。deadloader 不跟随此类重定向。
            [bad_redirect] 服务器发送了 deadloader 无法跟随的重定向。
            [too_many_redirects] 服务器重定向次数过多。
           *[not_listed] { $host } 不在允许的主机列表中，因此 deadloader 没有连接到它。
        }
    .todo =
        { $reason ->
            [not_listed] 如果你信任此主机，请在“设置 → 高级”中允许它。否则可以忽略此提示。
           *[not_https] 请稍后重试。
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
           *[other] Windows 无法更改这些文件。
        }
    .todo = 请关闭其他程序后重试。
e19 = 无法加载图片。
    .why =
        { $reason ->
            [no_response] 主机没有响应。
            [not_an_image] 该文件不是图片。
            [too_large] 图片过大。
           *[other] 主机没有发送可用的图片。
        }
    .todo = 占位图会保留。你可以重试。
e20 = 启用的模组过多。
    .why = 游戏还能加载 { $free } 个模组文件。此配置方案需要 { $wanted } 个。
    .todo = 请停用部分模组或少选一些附加内容。
e21 = 名为“{ $name }”的配置方案已存在。
    .why = 名称不区分大小写，因此“Main”和“main”是同一个名称。
    .todo = 请换一个名称。
e22 = “{ $name }”不能用作配置方案名称。
    .why = Windows 不允许将其用作文件名。例如：CON、以句点结尾，或包含 \ / : * ? " < > | 中的任一字符。
    .todo = 请换一个名称。
e23 = deadloader 无法读取其文件 { $file }。
    .why =
        { $reason ->
            [damaged_at] 文件已损坏（第 { $line } 行，第 { $column } 列）。
            [damaged] 文件已损坏。
            [newer] 它由更新版本的 deadloader 创建。
           *[invalid] 其内容与 deadloader 预期的不符。
        }
    .todo =
        { $kind ->
            [settings] 暂时使用默认设置。该文件保持不变。
            [manifest] 请恢复 manifest.json.bak，或更新 deadloader。
           *[other] 请从备份中恢复该文件，或更新 deadloader。
        }
e24 = 该文件已不在 GameBanana 上。
    .why = 作者已将其删除或替换。
    .todo = 请打开模组页面选择其他文件，或检查该模组是否有更新。
e25 = GameBanana 拒绝了请求。
    .why = 服务器返回了代码 { $status }。这通常是暂时的。
    .todo = 请稍后重试。如果问题持续出现，请在 deadloader 的 GitHub 页面上报告。
e26 = 无法修复此皮肤的镜头。
    .why =
        { $reason ->
            [unsupported] 其英雄模型的存储方式 deadloader 无法改写，因此未作任何更改。
            [nothing] deadloader 在文件中没有找到带旧镜头的英雄模型。
            [unreadable] 无法读取库中的文件。
           *[not_repaired] 修正后的副本仍是旧镜头，因此 deadloader 已将其丢弃。
        }
    .todo = 如果作者提供了更新的版本，请更新模组，或保持关闭。原始文件未被更改。
e27 = 模组未能下载。
    .why = 该文件目前在 GameBanana 上不可用。
    .todo = 请稍后重试，或在模组页面选择其他文件。
internal = deadloader 内部出现了问题。
    .why = 这是 deadloader 的错误。你没有做错任何事。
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
