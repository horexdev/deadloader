## Notifications

n1 = Deadlock이 업데이트되었습니다. 모드가 다시 켜졌습니다
    .why = 게임이 업데이트될 때마다 모드가 꺼집니다. deadloader가 다시 켰습니다.
n2 = { $name }을(를) 설치하고 켰습니다
n3 = 모드 업데이트 { $count }개를 사용할 수 있습니다
n4 = Deadlock이 실행 중입니다
    .why = 변경 사항은 게임을 종료하면 적용됩니다.
    .pending = 대기 중인 변경 사항 { $count }개
n5 =
    { $reason ->
        [completed] 중단된 변경 작업을 완료했습니다
       *[undone] 중단된 변경 작업을 취소했습니다. 게임 폴더는 이전 상태 그대로입니다
    }
n6 = 모드 폴더의 파일 { $count }개는 deadloader가 추가한 것이 아닙니다
n7 =
    { $when ->
        [today] 오프라인입니다. { $saved }에 저장된 카탈로그를 표시합니다
       *[earlier] 오프라인입니다. { $saved }에 저장된 카탈로그를 표시합니다
    }
    .why = 다시 온라인 상태가 되면 다운로드가 재개됩니다.
n8 = ‘{ $name }’ 프로필을 적용했습니다. 모드 { $count }개가 켜져 있습니다
n9 = deadloader { $version }을(를) 사용할 수 있습니다
n10 = 로컬 모드가 켜져 있습니다
    .why = 카탈로그가 꺼져 있으며 deadloader는 인터넷에 연결하지 않습니다.
n11 = deadloader와 Deadlock이 서로 다른 드라이브에 있어서 모드를 복사합니다
    .why = 디스크 공간을 { $size } 더 사용합니다.
n12 = Deadlock이 종료되었습니다. 변경 사항 { $count }개를 적용했습니다

## Errors: what happened, why, what to do

e1 = deadloader가 데이터를 저장할 수 없습니다.
    .why =
        { $reason ->
            [access_denied] Windows가 deadloader.exe가 있는 폴더에 파일 저장을 허용하지 않습니다(예: Program Files 안).
            [in_use] 다른 프로그램(주로 백신 프로그램)이 deadloader의 파일 하나를 열고 있습니다.
           *[other] { "" }
        }
    .todo =
        { $reason ->
            [in_use] 다른 프로그램을 닫고 다시 시도하세요.
           *[other] deadloader 폴더를 파일을 저장할 수 있는 위치(예: D:\Games\deadloader)로 옮기세요.
        }
e2 =
    { $reason ->
        [steam] Steam이 열리지 않았습니다.
       *[other] Deadlock을 찾을 수 없습니다.
    }
    .why =
        { $reason ->
            [steam] 이 PC에 Steam이 설치되어 있지 않을 수 있습니다.
           *[other] Steam 또는 Deadlock이 설치되어 있지 않거나 게임 폴더가 이동되었습니다.
        }
    .todo =
        { $reason ->
            [steam] Steam을 직접 열고 거기서 계속하세요.
           *[other] 게임 폴더를 직접 선택하세요.
        }
e3 = 다른 프로그램이 게임 파일 gameinfo.gi를 변경했습니다.
    .why = 파일이 원래대로 돌아올 때까지 모드가 로드되지 않습니다. Deadlock Mod Manager가 자주 변경합니다.
    .todo = Steam에서 게임 파일 무결성을 검사하세요. 나머지는 deadloader가 처리합니다.
e4 = 카탈로그를 표시할 수 없습니다.
    .why = 라이브러리와 프로필은 계속 작동합니다.
    .todo = deadloader 업데이트가 있는지 확인하거나 나중에 다시 시도하세요.
e5 = 지금 GameBanana에 문제가 있습니다.
    .todo =
        { $wait ->
            [seconds] deadloader가 { $retry_in_s }초 후에 다시 시도합니다.
           *[later] deadloader가 곧 다시 시도합니다.
        }
e6 =
    { $reason ->
        [local_mode] 로컬 모드가 켜져 있어 deadloader가 인터넷에 연결하지 않습니다.
        [download] 모드를 다운로드하지 못했습니다.
       *[other] deadloader가 연결하지 못했습니다.
    }
    .todo =
        { $reason ->
            [local_mode] 모드를 다운로드하려면 설정에서 카탈로그를 켜세요.
           *[other] 인터넷 연결을 확인한 후 다시 시도하세요.
        }
e7 = 다운로드한 파일이 손상되었습니다.
    .todo = 다시 다운로드하세요.
e8 =
    { $reason ->
        [not_a_vpk] 모드 파일이 손상되었습니다.
       *[damaged] 압축 파일을 풀 수 없습니다.
    }
    .why =
        { $reason ->
            [not_an_archive] ZIP, 7z 또는 RAR 압축 파일이 아닙니다.
            [encrypted] 비밀번호로 보호되어 있습니다.
            [unsupported] deadloader가 열 수 없는 종류의 압축 파일입니다.
            [not_a_vpk] deadloader가 { $entry } 파일을 읽을 수 없습니다.
           *[damaged] 손상된 것 같습니다.
        }
    .todo =
        { $reason ->
            [encrypted] 직접 압축을 푼 다음 ‘PC에서 추가’로 .vpk 파일을 추가하세요.
            [unsupported] 직접 압축을 푼 다음 ‘PC에서 추가’로 .vpk 파일을 추가하세요.
           *[damaged] 이 모드의 다른 파일을 사용해 보거나 제작자에게 알려 주세요.
        }
e9 =
    { $reason ->
        [ratio] 이 압축 파일은 위험할 수 있습니다.
       *[other] 압축 파일이 너무 큽니다.
    }
    .why =
        { $reason ->
            [too_large]
                { $measured ->
                    [yes] 압축을 풀면 { $unpacked }가 됩니다. 제한은 { $limit }입니다.
                   *[no] 압축을 풀면 크기가 제한({ $limit })을 넘습니다.
                }
            [too_many_files] 모드 파일이 { $found }개 들어 있습니다. 제한은 { $limit }개입니다.
            [ratio] { $entry } 파일은 해로운 압축 파일에서 자주 보이는 방식으로 압축했습니다.
            [memory] { "" }
           *[other] { "" }
        }
    .todo =
        { $reason ->
            [memory] 이 모드의 다른 파일을 사용해 보세요.
            [ratio] 출처를 신뢰할 때만 설치하세요. 그런 다음 설정 → 고급에서 제한을 늘리세요.
           *[other] 신뢰할 수 있는 파일이라면 설정 → 다운로드에서 제한을 늘리세요.
        }
e10 = 이 압축 파일에 모드 파일이 없습니다.
    .why =
        { $listing ->
            [files] .vpk 파일은 없고 { $contents }만 들어 있습니다.
           *[empty] 압축 파일이 비어 있습니다.
        }
    .todo = 이 모드의 다른 파일을 사용해 보세요. deadloader는 .vpk 모드 파일만 설치합니다.
e11 = deadloader가 이 RAR 압축 파일을 풀 수 없습니다.
    .todo = 7-Zip(무료)을 설치한 후 다시 시도하세요. 다운로드한 파일은 보관됩니다.
e12 = 디스크 공간이 부족합니다.
    .why =
        { $reason ->
            [space] 필요한 공간은 { $needed }인데 사용 가능한 공간은 { $available }뿐입니다.
           *[full] 디스크가 가득 찼습니다.
        }
    .todo = 공간을 확보하거나 라이브러리에서 오래된 모드 버전을 삭제한 후 다시 시도하세요.
e13 = Deadlock이 실행 중일 때는 변경 사항을 적용할 수 없습니다.
    .todo = Deadlock을 종료하세요. 종료 직후 deadloader가 변경 사항을 적용합니다.
e14 = 라이브러리의 모드 파일이 없거나 손상되었습니다.
    .todo = 모드를 삭제한 뒤 다시 설치하세요.
e15 = 링크를 열 수 없습니다.
    .why = Windows에 기본 브라우저가 설정되어 있지 않습니다.
    .todo = 링크를 복사해 직접 여세요.
e16 =
    { $reason ->
        [bad_address] GameBanana가 알려 준 주소가 작동하지 않습니다.
       *[not_listed]
            { $site ->
                [named] deadloader가 알 수 없는 사이트({ $host })에 연결하지 않았습니다.
               *[unnamed] deadloader가 알 수 없는 사이트에 연결하지 않았습니다.
            }
    }
    .todo =
        { $reason ->
            [bad_address] 나중에 다시 시도하세요.
           *[not_listed] 이 사이트를 신뢰한다면 설정 → 고급에서 허용하세요.
        }
e17 = 프로필을 가져올 수 없습니다.
    .why =
        { $reason ->
            [newer] 더 새로운 버전의 deadloader로 만든 프로필입니다.
            [unreadable] 파일을 읽을 수 없습니다. 이동 또는 삭제되었거나 다른 프로그램이 파일을 열고 있을 수 있습니다.
           *[not_a_profile] 이 파일은 deadloader 프로필이 아닙니다.
        }
    .todo =
        { $reason ->
            [newer] deadloader를 업데이트한 후 프로필을 다시 가져오세요.
            [unreadable] 파일이 그대로 있고 다른 프로그램에서 열려 있지 않은지 확인한 후 다시 시도하세요.
           *[not_a_profile] 올바른 파일을 선택했는지 확인하세요.
        }
e18 = 게임 폴더의 파일을 변경할 수 없습니다.
    .why =
        { $reason ->
            [access_denied] Windows가 게임 폴더에 대한 액세스를 거부했습니다.
            [in_use] 백신 프로그램이나 다른 모드 관리자 등 다른 프로그램이 파일을 사용 중입니다.
           *[other] { "" }
        }
    .todo = 다른 프로그램을 닫고 다시 시도하세요.
e19 = 이미지를 불러올 수 없습니다.
    .todo = 나중에 다시 시도하세요.
e20 = 활성화된 모드가 너무 많습니다.
    .why = 게임이 추가로 불러올 수 있는 모드 파일은 { $free }개입니다. 이 프로필에는 { $wanted }개가 필요합니다.
    .todo = 일부 모드를 끄거나 애드온을 더 적게 선택하세요.
e21 = ‘{ $name }’ 이름의 프로필이 이미 있습니다.
    .why = 대소문자를 구분하지 않으므로 ‘Main’과 ‘main’은 같은 이름입니다.
    .todo = 다른 이름을 선택하세요.
e22 = ‘{ $name }’은(는) 프로필 이름으로 사용할 수 없습니다.
    .todo = 다른 이름을 선택하세요. 끝에 마침표를 쓸 수 없고 \ / : * ? " < > | 문자도 쓸 수 없습니다.
e23 =
    { $kind ->
        [settings] deadloader가 설정을 읽을 수 없습니다.
        [manifest] deadloader가 라이브러리를 읽을 수 없습니다.
       *[other] deadloader가 자체 파일 { $file }을(를) 읽을 수 없습니다.
    }
    .why =
        { $reason ->
            [newer] 더 새로운 버전의 deadloader가 저장한 파일입니다.
           *[damaged] { $file } 파일이 손상되었습니다.
        }
    .todo =
        { $reason ->
            [newer] deadloader를 업데이트하세요.
           *[damaged]
                { $kind ->
                    [settings] 우선 기본 설정을 사용합니다. 파일은 그대로 둡니다.
                    [manifest] deadloader-data 폴더에 manifest.json.bak 파일이 있으면 deadloader를 닫고 manifest.json을 삭제한 다음 .bak 파일의 이름을 manifest.json으로 바꾸세요.
                   *[other] 백업이 있으면 백업에서 파일을 복원하세요.
                }
        }
e24 = 이 파일은 더 이상 GameBanana에 없습니다.
    .why = 작성자가 파일을 삭제하거나 교체했습니다.
    .todo = 모드 페이지를 열어 다른 파일을 선택하거나 모드 업데이트가 있는지 확인하세요.
e25 = GameBanana 쪽에 문제가 생겼습니다.
    .todo = 나중에 다시 시도하세요. 계속 발생하면 deadloader의 GitHub 페이지에 알려 주세요.
e26 = 이 스킨의 카메라를 복구할 수 없습니다.
    .todo = 새 버전이 있으면 모드를 업데이트하고, 없으면 꺼 두세요. 원본 파일은 그대로입니다.
e27 = 모드를 다운로드하지 못했습니다.
    .why = 지금은 GameBanana에서 이 파일을 받을 수 없습니다.
    .todo = 나중에 다시 시도하거나 모드 페이지에서 다른 파일을 선택하세요.
internal = deadloader에 문제가 생겼습니다.
    .todo = 다시 시도하세요. 문제가 계속되면 세부 정보에 있는 로그 항목을 첨부해 신고해 주세요.

## Buttons named in the texts above

action-retry = 다시 시도
action-open-release-page = 릴리스 페이지 열기

## Shared pieces

log-entry = 로그 항목 { $id }
list-more = { $count }개 더

## Sizes, labelled like Windows Explorer labels them

size-bytes = { $count }바이트
size-kb = { $value } KB
size-mb = { $value } MB
size-gb = { $value } GB
size-tb = { $value } TB
