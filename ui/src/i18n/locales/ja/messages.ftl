## Notifications

n1 = Deadlockが更新されました。MODは再び有効です
    .why = アップデートにより、gameinfo.giからMOD用の行がなくなりました。deadloaderがこの行を再び追加しました。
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
           *[other] Windowsがdeadloader.exeのあるフォルダーにファイルを保存できませんでした。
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
            [steam] Steamがインストールされていないか、WindowsがSteamのリンクの開き方を認識していません。
           *[other] SteamまたはDeadlockがインストールされていないか、ゲームフォルダーが移動されています。
        }
    .todo =
        { $reason ->
            [steam] 自分でSteamを開いて、そこで続けてください。
           *[other] ゲームフォルダーを自分で選択してください。
        }
e3 = 別のプログラムがgameinfo.giを変更しました。
    .why = このファイルは元の状態と一致しません。多くの場合、Deadlock Mod Managerによる変更です。deadloaderはほかのプログラムによる変更を上書きしません。
    .todo = Steamでゲームファイルの整合性を確認してください。その後、deadloaderが自分の行を追加します。
e4 = カタログを利用できません。
    .why = GameBananaのカタログの仕組みが変わったため、このバージョンのdeadloaderでは読み取れません。ライブラリとプロファイルは引き続き使えます。
    .todo = deadloaderのアップデートを確認するか、しばらくしてからもう一度お試しください。
e5 = GameBananaが混雑しています。
    .why =
        { $reason ->
            [rate_limited] 短時間にリクエストが多すぎます。
            [server] GameBananaのサーバーがエラーを返しました。
            [not_working] 現在、GameBananaが正常に動作していません。
           *[other] リクエストが多すぎるか、サーバーでエラーが発生しています。
        }
    .todo =
        { $wait ->
            [seconds] { $retry_in_s }秒後にdeadloaderが再試行します。
           *[later] まもなくdeadloaderが再試行します。
        }
e6 =
    { $reason ->
        [gave_up] MODをダウンロードできませんでした。
       *[other] ダウンロードに失敗しました。
    }
    .why =
        { $reason ->
            [local_mode] ローカルモードがオンで、deadloaderはインターネットに接続しません。
            [dns] ダウンロードサーバーのアドレスが見つかりませんでした。
            [connect] deadloaderがダウンロードサーバーに接続できませんでした。
            [tls] ダウンロードサーバーとの安全な接続を確立できませんでした。
            [timeout] サーバーの応答に時間がかかりすぎました。
            [connection_lost] 接続が切断されました。
            [http_status] サーバーがエラーを返しました（HTTP { $status }）。
            [gave_up] { "" }
           *[other] ダウンロードが中断されました。
        }
    .todo =
        { $reason ->
            [local_mode] MODをダウンロードするには、設定でカタログをオンにしてください。
            [gave_up] インターネット接続を確認してから、もう一度お試しください。
           *[other] 中断したところから再開されます。
        }
e7 = ダウンロードしたファイルが破損しています。
    .why =
        { $reason ->
            [size] ファイルサイズがGameBananaに記載されている値と一致しません。
           *[checksum] チェックサムがGameBananaに記載されている値と一致しません。
        }
    .todo = もう一度ダウンロードしてください。
e8 = アーカイブを展開できません。
    .why =
        { $reason ->
            [not_an_archive] このファイルはZIP、7z、RARのいずれのアーカイブでもありません。ダウンロードが完了していない可能性があります。
            [damaged] アーカイブが破損しています。
            [encrypted] アーカイブがパスワードで保護されています。
            [unsupported] deadloaderが読み取れない圧縮方式が使われています。
            [not_a_vpk] { $entry }は有効な.vpkファイルではありません。
           *[other] 破損しているか、対応していない形式です。
        }
    .todo = このMODの別のファイルを試すか、作者に問題を報告してください。
e9 = アーカイブが大きすぎるため、安全に展開できません。
    .why =
        { $reason ->
            [too_large]
                { $measured ->
                    [yes] 展開後は{ $unpacked }になります。上限は{ $limit }です。
                   *[no] 展開後のサイズが{ $limit }を超えます。
                }
            [too_many_files] MODファイルが{ $found }個含まれています。上限は{ $limit }個です。
            [ratio] { $entry }は{ $limit }倍を超える圧縮率で、悪意のあるアーカイブによく見られる特徴です。
            [memory] 展開には{ $needed }のメモリが必要です。上限は{ $limit }です。
           *[other] アーカイブの安全上の上限のいずれかを超えています。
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
e11 = このPCではRARアーカイブを展開できません。
    .why = Windows標準のツールではこのRARを読み取れず、7-ZipやWinRARも見つかりませんでした。
    .todo = 7-Zip（無料）をインストールしてから、もう一度お試しください。ダウンロードしたファイルは保持されます。
e12 = ディスクの空き容量が不足しています。
    .why =
        { $reason ->
            [space] { $needed }必要ですが、空き容量は{ $available }しかありません。
           *[full] ディスクがいっぱいです。
        }
    .todo = 空き容量を増やすか、ライブラリで古いMODバージョンを削除してから、もう一度お試しください。
e13 = Deadlockの実行中は変更を適用できません。
    .why = ゲームの実行中は、Windowsがゲームのファイルをロックします。
    .todo = Deadlockを終了してください。終了後すぐにdeadloaderが変更を適用します。
e14 = ライブラリ内のMODファイルが見つからないか、破損しています。
    .why = deadloaderの外部でファイルが変更または削除されました。
    .todo = MODを削除して、もう一度インストールしてください。
e15 = リンクを開けませんでした。
    .why = Windowsで既定のブラウザーが設定されていません。
    .todo = リンクをコピーして、ご自身で開いてください。
e16 = リクエストをブロックしました。
    .why =
        { $reason ->
            [not_https] サーバーがHTTPSではないアドレスにリダイレクトしました。deadloaderはこのようなリダイレクトには従いません。
            [bad_redirect] deadloaderが従えないリダイレクトがサーバーから送られてきました。
            [too_many_redirects] サーバーのリダイレクト回数が多すぎます。
           *[not_listed] { $host }は許可されたホストの一覧にないため、deadloaderは接続しませんでした。
        }
    .todo =
        { $reason ->
            [not_listed] このホストを信頼できる場合は、設定 → 詳細で許可してください。それ以外の場合は、このメッセージを無視してかまいません。
           *[not_https] しばらくしてからもう一度お試しください。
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
           *[other] Windowsがファイルを変更できませんでした。
        }
    .todo = ほかのプログラムを閉じてから、もう一度お試しください。
e19 = 画像を読み込めませんでした。
    .why =
        { $reason ->
            [no_response] ホストが応答しませんでした。
            [not_an_image] このファイルは画像ではありません。
            [too_large] 画像が大きすぎます。
           *[other] ホストから使用できる画像が送られてきませんでした。
        }
    .todo = プレースホルダーはそのまま表示されます。もう一度試すこともできます。
e20 = 有効なMODが多すぎます。
    .why = ゲームが追加で読み込めるMODファイルは{ $free }個です。このプロファイルには{ $wanted }個必要です。
    .todo = いくつかのMODを無効にするか、アドオンの数を減らしてください。
e21 = 「{ $name }」という名前のプロファイルはすでにあります。
    .why = 大文字と小文字は区別されないため、「Main」と「main」は同じ名前として扱われます。
    .todo = 別の名前を選んでください。
e22 = 「{ $name }」はプロファイル名に使用できません。
    .why = Windowsではファイル名として使用できない名前です。例: CON、末尾のピリオド、\ / : * ? " < > | のいずれかの文字。
    .todo = 別の名前を選んでください。
e23 = deadloaderが自身のファイル{ $file }を読み取れません。
    .why =
        { $reason ->
            [damaged_at] ファイルが破損しています（{ $line }行目、{ $column }列目）。
            [damaged] ファイルが破損しています。
            [newer] 新しいバージョンのdeadloaderで作成されたファイルです。
           *[invalid] ファイルの内容が、deadloaderが想定しているものと異なります。
        }
    .todo =
        { $kind ->
            [settings] 当面は既定の設定が使用されます。ファイルはそのまま残ります。
            [manifest] manifest.json.bakを復元するか、deadloaderをアップデートしてください。
           *[other] バックアップからファイルを復元するか、deadloaderをアップデートしてください。
        }
e24 = このファイルはGameBananaにもうありません。
    .why = 作者が削除または差し替えました。
    .todo = MODのページを開いて別のファイルを選ぶか、MODのアップデートを確認してください。
e25 = GameBananaがリクエストを拒否しました。
    .why = サーバーがコード{ $status }で応答しました。通常は一時的なものです。
    .todo = しばらくしてからもう一度お試しください。繰り返し起こる場合は、deadloaderのGitHubページで報告してください。
e26 = このスキンのカメラを修復できませんでした。
    .why =
        { $reason ->
            [unsupported] ヒーローモデルが deadloader では書き換えられない形式で保存されているため、何も変更していません。
            [nothing] ファイル内に旧カメラのヒーローモデルが見つかりませんでした。
            [unreadable] ライブラリ内のファイルを読み取れませんでした。
           *[not_repaired] 修正したコピーのカメラが旧いままだったため、deadloader はコピーを破棄しました。
        }
    .todo = 作者が新しいバージョンを公開していれば Mod を更新するか、無効のままにしてください。元のファイルは変更されていません。
e27 = MODをダウンロードできませんでした。
    .why = このファイルは現在GameBananaで利用できません。
    .todo = しばらくしてからもう一度試すか、MODのページで別のファイルを選んでください。
internal = deadloaderの内部で問題が発生しました。
    .why = これはdeadloaderの不具合です。あなたの操作に問題はありません。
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
