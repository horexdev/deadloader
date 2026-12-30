## Notifications

n1 = Deadlockが更新されました。MODは再び有効です
    .why = ゲームがアップデートされるたびに、MODはオフになります。deadloaderが再びオンにしました。
n2 = { $name }をインストールして有効にしました
n3 = { $count }件のMODアップデートがあります
n4 = Deadlockが実行中です
    .why = ゲームを終了すると変更が適用されます。
    .pending = 保留中の変更: { $count }件
n5 =
    { $reason ->
        [completed] 中断された変更を完了しました
       *[undone] 中断された変更を元に戻しました。ゲームフォルダーは元の状態のままです
    }
n6 = MODフォルダー内の{ $count }個のファイルは、deadloaderが追加したものではありません
n7 =
    { $when ->
        [today] オフラインです。{ $saved }に保存したカタログを表示しています
       *[earlier] オフラインです。{ $saved }に保存したカタログを表示しています
    }
    .why = オンラインに戻るとダウンロードが再開されます。
n8 = プロファイル「{ $name }」を適用しました。{ $count }個のMODが有効です
n9 = deadloader { $version }を利用できます
n10 = ローカルモードがオンです
    .why = カタログはオフで、deadloaderはインターネットに接続しません。
n11 = deadloaderとDeadlockが別のドライブにあるため、MODはコピーされます
    .why = ディスク容量を{ $size }余分に使用します。
n12 = Deadlockが終了しました。{ $count }件の変更を適用しました

## Errors: what happened, why, what to do

e1 = deadloaderがデータを保存できません。
    .why =
        { $reason ->
            [access_denied] Windowsが、deadloader.exeのあるフォルダー（Program Files内など）へのファイルの保存を許可していません。
            [in_use] 別のプログラム（多くの場合はウイルス対策ソフト）が、deadloaderのファイルを開いています。
           *[other] { "" }
        }
    .todo =
        { $reason ->
            [in_use] ほかのプログラムを閉じてから、もう一度お試しください。
           *[other] deadloaderのフォルダーを、ファイルを保存できる場所（例: D:\Games\deadloader）に移動してください。
        }
e2 =
    { $reason ->
        [steam] Steamが開きませんでした。
       *[other] Deadlockが見つかりません。
    }
    .why =
        { $reason ->
            [steam] このPCにSteamがインストールされていない可能性があります。
           *[other] SteamまたはDeadlockがインストールされていないか、ゲームフォルダーが移動されています。
        }
    .todo =
        { $reason ->
            [steam] 自分でSteamを開いて、そこで続けてください。
           *[other] ゲームフォルダーを自分で選択してください。
        }
e3 = 別のプログラムがゲームのファイルgameinfo.giを変更しました。
    .why = ファイルが元に戻るまで、MODは読み込まれません。Deadlock Mod Managerがよく変更します。
    .todo = Steamでゲームファイルの整合性を確認してください。残りはdeadloaderが行います。
e4 = カタログを表示できません。
    .why = ライブラリとプロファイルは引き続き使えます。
    .todo = deadloaderのアップデートを確認するか、しばらくしてからもう一度お試しください。
e5 = 現在、GameBananaの調子がよくありません。
    .todo =
        { $wait ->
            [seconds] { $retry_in_s }秒後にdeadloaderが再試行します。
           *[later] まもなくdeadloaderが再試行します。
        }
e6 =
    { $reason ->
        [local_mode] ローカルモードがオンのため、deadloaderはインターネットに接続しません。
        [download] MODをダウンロードできませんでした。
       *[other] deadloaderは接続できませんでした。
    }
    .todo =
        { $reason ->
            [local_mode] MODをダウンロードするには、設定でカタログをオンにしてください。
           *[other] インターネット接続を確認してから、もう一度お試しください。
        }
e7 = ダウンロードしたファイルが破損しています。
    .todo = もう一度ダウンロードしてください。
e8 =
    { $reason ->
        [not_a_vpk] MODファイルが破損しています。
       *[damaged] アーカイブを展開できません。
    }
    .why =
        { $reason ->
            [not_an_archive] このファイルはZIP、7z、RARのアーカイブではありません。
            [encrypted] パスワードで保護されています。
            [unsupported] この種類のアーカイブはdeadloaderでは開けません。
            [not_a_vpk] deadloaderは{ $entry }を読み取れません。
           *[damaged] 破損しているようです。
        }
    .todo =
        { $reason ->
            [encrypted] 自分で展開してから、「PCから追加」で.vpkファイルを追加してください。
            [unsupported] 自分で展開してから、「PCから追加」で.vpkファイルを追加してください。
           *[damaged] このMODの別のファイルを試すか、作者に知らせてください。
        }
e9 =
    { $reason ->
        [ratio] このアーカイブは危険な可能性があります。
       *[other] アーカイブが大きすぎます。
    }
    .why =
        { $reason ->
            [too_large]
                { $measured ->
                    [yes] 展開後は{ $unpacked }になります。上限は{ $limit }です。
                   *[no] 展開後のサイズが{ $limit }を超えます。
                }
            [too_many_files] MODファイルが{ $found }個含まれています。上限は{ $limit }個です。
            [ratio] { $entry }は、有害なアーカイブによくある方法でまとめられています。
            [memory] { "" }
           *[other] { "" }
        }
    .todo =
        { $reason ->
            [memory] このMODの別のファイルを試してください。
            [ratio] 入手元を信頼できる場合にのみインストールしてください。その場合は、設定 → 詳細で上限を引き上げてください。
           *[other] 信頼できるアーカイブであれば、設定 → ダウンロードで上限を引き上げてください。
        }
e10 = このアーカイブにはMODファイルがありません。
    .why =
        { $listing ->
            [files] .vpkファイルは含まれておらず、{ $contents }のみです。
           *[empty] アーカイブが空です。
        }
    .todo = このMODの別のファイルを試してください。deadloaderがインストールできるのは.vpkのMODファイルだけです。
e11 = deadloaderはこのRARアーカイブを展開できません。
    .todo = 7-Zip（無料）をインストールしてから、もう一度お試しください。ダウンロードしたファイルは保持されます。
e12 = ディスクの空き容量が不足しています。
    .why =
        { $reason ->
            [space] { $needed }必要ですが、空き容量は{ $available }しかありません。
           *[full] ディスクがいっぱいです。
        }
    .todo = 空き容量を増やすか、ライブラリで古いMODバージョンを削除してから、もう一度お試しください。
e13 = Deadlockの実行中は変更を適用できません。
    .todo = Deadlockを終了してください。終了後すぐにdeadloaderが変更を適用します。
e14 = ライブラリ内のMODファイルが見つからないか、破損しています。
    .todo = MODを削除して、もう一度インストールしてください。
e15 = リンクを開けませんでした。
    .why = Windowsで既定のブラウザーが設定されていません。
    .todo = リンクをコピーして、ご自身で開いてください。
e16 =
    { $reason ->
        [bad_address] GameBananaから届いたアドレスが使えません。
       *[not_listed]
            { $site ->
                [named] deadloaderは知らないサイト（{ $host }）への接続を見送りました。
               *[unnamed] deadloaderは知らないサイトへの接続を見送りました。
            }
    }
    .todo =
        { $reason ->
            [bad_address] しばらくしてからもう一度お試しください。
           *[not_listed] このサイトを信頼できる場合は、設定 → 詳細で許可してください。
        }
e17 = プロファイルをインポートできませんでした。
    .why =
        { $reason ->
            [newer] 新しいバージョンのdeadloaderで作成されたプロファイルです。
            [unreadable] ファイルを読み取れません。移動または削除されたか、別のプログラムで開かれている可能性があります。
           *[not_a_profile] このファイルはdeadloaderのプロファイルではありません。
        }
    .todo =
        { $reason ->
            [newer] deadloaderをアップデートしてから、もう一度インポートしてください。
            [unreadable] ファイルが存在し、ほかのプログラムで開かれていないことを確認してから、もう一度お試しください。
           *[not_a_profile] 正しいファイルを選んだか確認してください。
        }
e18 = ゲームフォルダー内のファイルを変更できませんでした。
    .why =
        { $reason ->
            [access_denied] Windowsがゲームフォルダーへのアクセスを拒否しました。
            [in_use] ウイルス対策ソフトや別のMODマネージャーなど、ほかのプログラムがファイルを使用しています。
           *[other] { "" }
        }
    .todo = ほかのプログラムを閉じてから、もう一度お試しください。
e19 = 画像を読み込めませんでした。
    .todo = しばらくしてからもう一度お試しください。
e20 = 有効なMODが多すぎます。
    .why = ゲームが追加で読み込めるMODファイルは{ $free }個です。このプロファイルには{ $wanted }個必要です。
    .todo = いくつかのMODを無効にするか、アドオンの数を減らしてください。
e21 = 「{ $name }」という名前のプロファイルはすでにあります。
    .why = 大文字と小文字は区別されないため、「Main」と「main」は同じ名前として扱われます。
    .todo = 別の名前を選んでください。
e22 = 「{ $name }」はプロファイル名に使用できません。
    .todo = 別の名前を選んでください。末尾のピリオドと \ / : * ? " < > | は使えません。
e23 =
    { $kind ->
        [settings] deadloaderが設定を読み取れません。
        [manifest] deadloaderがライブラリを読み取れません。
       *[other] deadloaderが自身のファイル{ $file }を読み取れません。
    }
    .why =
        { $reason ->
            [newer] 新しいバージョンのdeadloaderで保存されたファイルです。
           *[damaged] ファイル{ $file }が破損しています。
        }
    .todo =
        { $reason ->
            [newer] deadloaderをアップデートしてください。
           *[damaged]
                { $kind ->
                    [settings] 当面は既定の設定が使用されます。ファイルはそのまま残ります。
                    [manifest] deadloader-dataフォルダーにmanifest.json.bakがある場合は、deadloaderを閉じ、manifest.jsonを削除して、.bakファイルの名前をmanifest.jsonに変更してください。
                   *[other] バックアップがある場合は、そこからファイルを復元してください。
                }
        }
e24 = このファイルはGameBananaにもうありません。
    .why = 作者が削除または差し替えました。
    .todo = MODのページを開いて別のファイルを選ぶか、MODのアップデートを確認してください。
e25 = GameBanana側で問題が発生しました。
    .todo = しばらくしてからもう一度お試しください。繰り返し起こる場合は、deadloaderのGitHubページで報告してください。
e26 = このスキンのカメラを修復できませんでした。
    .todo = 新しいバージョンがあればMODをアップデートし、なければオフのままにしてください。元のファイルは変わっていません。
e27 = MODをダウンロードできませんでした。
    .why = このファイルは現在GameBananaで利用できません。
    .todo = しばらくしてからもう一度試すか、MODのページで別のファイルを選んでください。
internal = deadloaderで問題が発生しました。
    .todo = もう一度お試しください。繰り返し発生する場合は報告し、[詳細]にあるログエントリを添えてください。

## Buttons named in the texts above

action-retry = 再試行
action-open-release-page = リリースページを開く

## Shared pieces

log-entry = ログエントリ { $id }
list-more = ほか{ $count }件

## Sizes, labelled like Windows Explorer labels them

size-bytes = { $count } バイト
size-kb = { $value } KB
size-mb = { $value } MB
size-gb = { $value } GB
size-tb = { $value } TB
