<p align="center"><img src="src-tauri/icons/128x128.png" width="96" alt=""></p>

# Hikae（控え）

[![build](https://github.com/hiromame-s46/Hikae/actions/workflows/build.yml/badge.svg)](https://github.com/hiromame-s46/Hikae/actions/workflows/build.yml)
[![License MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[ダウンロード](https://github.com/hiromame-s46/Hikae/releases) · [使い方](#使い方) · [よくある質問](#よくある質問) · [English](#english)

**さっきコピーした文章も、昨日のスクリーンショットも、入力中の場所から探せます。**
Hikae は macOS と Windows のメニューバー／通知領域に常駐するクリップボード履歴アプリです。

![見本データで履歴とコピー元、全文のプレビューを表示したパネル](previews/panel.png)

## 特徴

- **読みで検索**　「ぎじろく」で「議事録」を検索できます。画像内の文字も端末内で読み取り、テキストとして貼り付けられます。
- **選んだ順にまとめて貼り付け**　住所と名前を改行でつなぐ、表計算用にタブで区切る、複数の画像を縦につなぐなど、貼り付け前に結果を確認できます。
- **片手で選択**　呼び出しキーを押したまま V で候補を送り、修飾キーを離して確定します。
- **よく使うものを整理**　定型文をピン留めしたり、案件ごとに色付きカテゴリを作ったりできます。
- **端末内で処理**　Rust と OS 標準の WebView を使い、検索用の読みと OCR にも OS の機能を使います。

> [!IMPORTANT]
> 履歴はアプリ独自の暗号化を行わずに保存します。初期設定は最大 5,000 件、保存期間の制限なし、画像の文字認識オンです。機密情報を扱う前に、除外アプリと記録の一時停止を確認してください。[保存内容と制限](SECURITY.md)

## インストール

[Releases](https://github.com/hiromame-s46/Hikae/releases) の **Assets** から、お使いの機種に合うファイルを選びます。該当するファイルがまだない場合は[ソースからビルド](#開発)できます。

| 環境 | ファイル名の目印 | 手順 |
| --- | --- | --- |
| macOS 12 以降、Apple シリコン | aarch64 / arm64・.dmg | 開いて Hikae を「アプリケーション」にドラッグ |
| macOS 12 以降、Intel | x86_64 / x64・.dmg | 同上 |
| Windows 10 / 11、Intel・AMD | x86_64 / x64・.exe | インストーラーを実行 |
| Windows 11、Arm | aarch64 / arm64・.exe | 同上 |

Mac は「この Mac について」、Windows は「設定 → システム → バージョン情報」で CPU を確認できます。Windows で WebView2 がない場合、セットアップ時にダウンロードが必要です。

macOS 版はアドホック署名で Apple の公証は受けていません。Windows 版も発行元の署名がありません。OS が起動を制限することがあります。配布元を確認し、同じリリースの SHA256SUMS.txt と次の結果を照合してください。ファイル名は実際のものに置き換えます。

```sh
# macOS
shasum -a 256 Hikae.dmg
```
```powershell
# Windows
Get-FileHash .\Hikae.exe -Algorithm SHA256
```

値が違う場合は実行を中止してください。チェックサムはファイルの一致を確認するもので、発行元の保証にはなりません。

## 最初の 1 分

1. Hikae を起動し、案内で呼び出しキーを確認します。Mac で自動貼り付けを使う場合は「貼り付けの許可」を設定します。
2. メモ帳などで「会議の議事録」と「来週の予定」を順にコピーします。
3. 入力欄を選び、Mac で **⇧⌘V**、Windows で **Ctrl+Shift+V** を押して離します。「会議」と入力し、Enter で貼り付けます。

<details>
<summary>設定画面と操作デモを見る（見本データ）</summary>

![貼り付けの操作デモとショートカット設定](previews/settings.png)

</details>

## 使い方

| 操作 | macOS | Windows |
| --- | --- | --- |
| 履歴を開く | `⇧⌘V` | `Ctrl+Shift+V` |
| 貼り付け | `↵` / クリック | `Enter` / クリック |
| コピーのみ（貼り付けない） | `⌘↵` | `Ctrl+Enter` |
| N 番目を貼り付け | `⌘1`〜`⌘9` | `Ctrl+1`〜`Ctrl+9` |
| その他の操作（メニュー） | `⌘K` / 右クリック | `Ctrl+K` / 右クリック |
| 編集して貼り付け | `⌘E` → 編集 → `⌘↵` | `Ctrl+E` → 編集 → `Ctrl+Enter` |
| URL をブラウザで開く | `⌘O` | `Ctrl+O` |
| ピン留め / 外す | `⌘P` | `Ctrl+P` |
| 絞り込みの切り替え（すべて・ピン留め・画像・リンク・色・カテゴリ） | `Tab` / `⇧Tab` | `Tab` / `Shift+Tab` |
| 削除 / 取り消し | `⌘⌫` / `⌘Z` | `Ctrl+Backspace` / `Ctrl+Z` |
| 先頭 / 末尾へ | `⌘↑` / `⌘↓` | `Ctrl+↑` / `Ctrl+↓` |
| 設定 | `⌘,` | `Ctrl+,` |
| 閉じる | `Esc`（絞り込み中は「すべて」へ戻る） | `Esc` |
| 複数を選ぶ | `⇧↑` / `⇧↓`、`⌘` + クリック | `Shift+↑` / `Shift+↓`、`Ctrl` + クリック |
| 候補を順に送って貼る | `⇧⌘` を押したまま `V` を押すたびに次へ、`⌘` を離すと貼り付け | `Ctrl+Shift` を押したまま `V`、`Ctrl` を離すと貼り付け |
| 片手で選んで貼る（パネルを開いた後） | `⌘` を押したまま `V` で次へ、`⌘` を離すと貼り付け | `Ctrl` を押したまま `V`、`Ctrl` を離すと貼り付け |

- 入力するとそのまま検索になります。スペース区切りで AND 検索、日本語の部分一致に対応しています（FTS5 trigram）
- **ひらがなで探せます**: 漢字・カタカナを含む項目には、記録するときに読み（ひらがな）を付けておきます（macOS: CFStringTokenizer、Windows: JapanesePhoneticAnalyzer）。「ぎじろく」で「議事録」、「こーひー」で「コーヒー」が見つかります。カタカナで入力しても同じです
- **画像の中の文字で探せます**: コピーした画像の文字を読み取り（macOS: Vision、Windows: Windows.Media.Ocr）、検索の対象にします。読み取った文字は吹き出しに出て、「文字を貼り付け」で使えます。読み取りは別プロセス（`hikae --ocr`）を低い優先度で起動して行い、終わればメモリごと手放します。設定でオフにできます
- **カテゴリ**: 「仕事」「コード」など、自分で作った分類に項目を入れられます（`⌘K` →「〇〇に入れる」、または名前を入力して「新しいカテゴリにして入れる」）。タブの「+」からも作れます。設定画面で名前・色・並び順を変えられます。カテゴリに入れたものとピン留めしたものは、件数上限や保存期間では消えません
- 一覧は常に新しい順で、`⌘1` が直前のコピーです（`⌘` を押している間、番号が出ます）
- 行の左にはコピー元アプリのアイコンが出ます（macOS。初めてのアプリのときに 64px の PNG を作って保存します）
- 日本語入力の変換中に `Enter` を押しても貼り付けません
- `⌘K` のメニューには、選んだ項目に合わせた操作が出ます。テキストは「前後の空白を除く」「1 行にする（日本語は詰めてつなぐ）」「全角英数を半角に」、色は HEX / RGB / HSL / OKLCH を選んで貼り付けられます。変換する操作には、貼り付ける内容が添えて表示されます
- **まとめて貼る**: 複数選ぶと、選んだ順に番号が付き、吹き出しに貼り付け順と結果が出ます。上下ボタンで並べ替え、「逆順」で反転できます。区切りは改行・空行・空白・タブ・なしから選べます（初期値は設定で変更）。文章は一覧の省略表示ではなく原文を使います。画像だけなら縦か横に 1 枚へ連結し、文章と画像が混ざるときは画像入りの HTML と文字だけの形式を同時に渡します。検索やカテゴリを切り替えても選択は保たれます
- **呼び出しキーで候補を送る**: `⇧⌘V` で開いたあと、`⌘` を押したまま `V` をもう一度押すたびに 1 行ずつ下へ進み、`⌘` を離すと選んだものを貼り付けます。開いてすぐ離したときは、これまでどおり一覧が開いたままになります（検索・選択ができます）。一度離してから呼び出しキーを押すと閉じます。呼び出しキーを変えた場合は、そのキーと修飾キー（`⇧` 以外）で同じように動きます
- **片手で選ぶ**: パネルを開いたあと、`⌘` を押したまま `V` を押すたびに次の行へ進み、`⌘` を離した時点で 1 回だけ貼り付けます（`V` を離しても確定しません。`Esc` で取りやめ）。設定の「片手で選ぶ」をオンにすると、ふだんの `⌘V` を長押し（270ms）するだけでパネルが開きます。短く押したときは、履歴にもクリップボードにも触れず通常の貼り付けになります
- **カーソルの位置**: パネルは 1 行目（画像なら画像行）の中央がカーソルに重なるように開きます。画面の上端では検索欄を下に回し、下端では最新の行を下にして上向きに開きます。画面の倍率が違うディスプレイでも同じ単位で計算します（`placement.rs`）
- 編集して貼り付けても、元の履歴は変わりません（編集後の内容が新しい履歴として「Hikae」から記録されます）
- **すりガラス**（macOS）: パネル・設定・案内の背景を半透明にして、後ろの画面をぼかして見せます。ぼかしは OS（NSVisualEffectView）が描き、パネルでは一覧と吹き出しの形に合わせて型抜きします（画面側がカードの位置を送り、`glass.rs` が型を作る）。パネルが隠れている間は何も動きません。設定の「見た目」でオフにできます。Windows はいまは不透明です
### はじめて起動したとき

「ようこそ」画面が開き、1 ページずつ案内します（上に進み具合、下に「戻る」）。案内を終えるまでは、アプリを開くたびにこの画面が出ます（メニューバーの「はじめの案内…」からも開けます）。

1. ようこそ（何ができるか、履歴は外へ送らないこと）
2. 貼り付けの許可（macOS のみ。「許可する…」で macOS のダイアログが出て、システム設定の一覧に Hikae が加わります。オンにすると自動で反映されます。「あとで」で飛ばせます）
3. キー（履歴を開くキーをその場で変更、`⌘V` 長押しで開く設定。他のアプリが使っていて登録できないときは、その場で知らせます）
4. 試してみる（見本 3 件で複数選択と片手操作を練習。実際の履歴で「コピーした」「開いた」「貼り付けた」を確かめる練習もあります）
5. 準備完了（`⌘K`・`Tab`・ひらがな検索・画像の文字検索の紹介、ログイン時に起動）

案内と設定には、「履歴を開く」「片手で選ぶ」「まとめて貼る」の操作デモがあります。押しているキー・選ばれる行・貼り付け結果が同期して動き、キー表示は OS と設定したショートカットに合わせます。再生・一時停止・シークができ、「視差効果を減らす」がオンなら静止画から始まります。デモはアプリ内で描画し（`src/guide/`）、ネットワークは使いません。履歴パネルには読み込まないので常駐メモリは増えません

パネルや設定の「許可する」からは、案内の「貼り付けの許可」のページが直接開きます。

案内を終えたあとは、Finder やスタートメニューから開くとパネルが出ます（ログイン時の自動起動では何も出さずに常駐します）。

macOS の許可がないと、選んだ項目はコピーまでで、自動では貼り付けません。そのときはパネルの下に「許可する」が出ます。

## 開発

必要なもの: Node.js 24、Rust（stable）、macOS は Xcode Command Line Tools、Windows は WebView2（Windows 11 は標準搭載）

```sh
npm ci
npm run dev          # UI だけをブラウザで確認（見本データで動作）http://localhost:1420
npm run tauri dev    # アプリとして起動
npm run tauri build  # 配布用ビルド（.dmg / .exe）
cargo test --manifest-path src-tauri/Cargo.toml
npm run check        # Svelte / TypeScript の型チェック
npm test             # 選択範囲・並び順のテスト
npx playwright-core install chromium --only-shell
npm run build && npm run test:ui  # ビルド済み画面を非表示ブラウザで操作するテスト（見本データのみ。要 playwright-core のブラウザ）
```

開発時は `npm run tauri dev` のターミナルに `[hikae INFO]` のログ（クリップボードの記録、パネルの表示位置・フォーカスなど）が出ます。配布版は警告以上のみです。

macOS の貼り付けと許可について:

- 貼り付けは次の順に試します（`paste.rs`）。前面が Hikae 自身なら自分の画面で `paste:`、「キー入力の送信」（kTCCServicePostEvent）が許可されていれば ⌘V を送る（CGEventPost）、そうでなく「アクセシビリティ」だけが許可されていれば、前面アプリの「編集 › ペースト」メニューを押す（AXUIElementPerformAction）
- macOS 27 では、システム設定でアクセシビリティをオンにしても、キー入力の送信は拒否されたままのことがあります（`log show --predicate 'process == "tccd"'` で `kTCCServicePostEvent` が `authValue=0`）。そのとき ⌘V は何のエラーもなく捨てられるため、送れるかを `CGPreflightPostEventAccess` で先に確かめ、送れなければメニューを押す方法に切り替えます
- 開発時のログには、どの方法で貼り付けたか（`paste into <アプリ> via keystroke / menu / own / none`）が出ます
- `npm run tauri dev` で動かしているときは、Hikae ではなく**起動したターミナル**（Terminal / iTerm など）に許可が必要です
- 配布版はアドホック署名（`signingIdentity: "-"`）です。ビルドし直すと、システム設定ではオンのままでも許可が効かなくなります。そのときは案内の「許可をやり直す」を押すと、`tccutil reset Accessibility` と `tccutil reset PostEvent` を実行してから許可を求め直します
- システム設定は `open` コマンドではなく NSWorkspace で開きます（強化ランタイムでは `open` が Apple Events の権限不足で止められることがあるため）

ブラウザ確認用の URL パラメータ: `?empty`（履歴なし）、`?paused`（一時停止中）、`?noax`（許可なし）、`?nopost`（アクセシビリティのみ許可）、`?nocats`（カテゴリなし）、`?side=left`（吹き出しを左に）、`?noicons`（アプリアイコンなし）、`?new`（案内前）、`?step=permission`（案内を途中から）、`?platform=windows`、`?noglass`（すりガラスなし。ありのときは壁紙と backdrop-filter で OS のぼかしを真似ます）、`#settings`（設定画面）、`#welcome`（ようこそ画面）

画像の文字読み取りだけを試す: `src-tauri/target/debug/hikae --ocr 画像.png`（読み取った文字を標準出力に出して終わります）

すりガラスを実機で確かめる: 開発版（デバッグビルド）は `HIKAE_PANEL_AT="120,140"` でパネルの左上を固定できます（論理座標）。決まった背景の上に出して撮るときに使います。開発版を `cargo build` で作るときは `TAURI_CONFIG='{"identifier":"app.hikae.clipboard.dev"}'` を付けてください（付けないと普段使いの Hikae とデータ・起動中のアプリを共有します）

### 構成

```
src/                 UI（Svelte 5）
  panel/             履歴パネル（一覧と吹き出し。寸法は panel/layout.ts と placement.rs で揃える。複数選択は selection.ts）
  guide/             案内・設定の操作デモと練習
  welcome/           はじめの案内
  settings/          設定ウィンドウ（開いたときだけ作られ、閉じると破棄）
  lib/api.ts         Rust 側コマンドの呼び出し（ブラウザでは lib/mock.ts）
src-tauri/src/
  capture.rs         クリップボード監視と記録（機密・除外アプリの判定、読みの付与）
  db.rs              SQLite + FTS5 trigram（本文・読み・画像の文字）、カテゴリ、版の移行（user_version）
  reading.rs         検索用の読み（ひらがな）
  ocr.rs             画像の文字読み取り（別プロセスで実行）
  background.rs      読みの後追い・画像の文字読み取りを順に行うスレッド
  window.rs          パネルの表示、メニューバー / タスクトレイ
  placement.rs       パネルの位置（1 行目をカーソルに合わせる、上端・下端での向き）
  quick.rs           ⌘V 長押しの判定と片手操作の確定
  batch.rs           複数項目をまとめる（区切り、画像の連結、HTML）
  mac_panel.rs       macOS: アプリをアクティブにしないパネル（NSPanel）
  glass.rs           macOS: すりガラス（NSVisualEffectView をパネルの形に型抜き）
  paste.rs           貼り付け（⌘V / メニューの「ペースト」/ Ctrl+V）、macOS の許可（確認・要求・やり直し）
  source_app.rs      コピー元アプリの取得とアイコンの書き出し（NSWorkspace / GetForegroundWindow）
```

データの保存先: `~/Library/Application Support/app.hikae.clipboard`（macOS）、`%APPDATA%\app.hikae.clipboard`（Windows）

## ロードマップ

- [ ] **履歴の暗号化**（SQLCipher、鍵は Keychain / Windows 資格情報マネージャー）
- [ ] Windows: パネルを隠している間は WebView2 のメモリ使用量を下げる（MemoryUsageTargetLevel）
- [ ] 仮想スクロール（10 万件規模）
- [ ] リッチテキスト / HTML / ファイルの履歴、テキストのみで貼り付け
- [ ] スニペット（フォルダ・差し込み項目）
- [x] 画像内の文字検索（macOS Vision / Windows.Media.Ocr、端末内で処理）
- [x] ひらがなで漢字を検索、カテゴリ
- [x] 複数をまとめて貼り付け、片手で選んで貼り付け
- [ ] 一時履歴モード（画面共有中は通常の履歴を隠す）
- [ ] Windows: コピー元アプリのアイコン
- [ ] Windows: すりガラス（Mica / Acrylic。パネルは透明なウィンドウにカードを 2 枚描いているので、形の切り抜きが要る）
- [ ] コード署名・公証、自動アップデート（オプトイン）

## よくある質問

| 症状 | 確認すること |
| --- | --- |
| キーを押しても開かない | メニューバー／通知領域から設定を開き、他のアプリと重ならないキーを登録します。 |
| Mac で選択しても貼り付けられない | まず ⌘V で手動貼り付けを試します。更新後は「はじめの案内」から許可をやり直してください。 |
| 履歴に出てこない | 記録の一時停止、除外アプリ、選択中のカテゴリを確認します。 |
| 画像内の文字が見つからない | 文字認識を有効にして処理を待ちます。画像の解像度や OS の対応言語により認識結果は変わります。 |
| 古い項目が消えない | ピン留めとカテゴリへの登録を解除し、必要な項目だけ手動で削除します。 |

## 更新とアンインストール

更新前に Hikae を終了し、同じ CPU 向けの新しい版をインストールします。履歴を残す場合はデータフォルダを維持してください。

削除時はログイン時の起動をオフにし、常駐メニューから終了します。Mac はアプリケーションから Hikae をゴミ箱に移し、不要なアクセシビリティ許可を外します。Windows は「インストールされているアプリ」からアンインストールします。履歴と設定も消したい場合に限り、上記のデータ保存先を確認して削除します。OS のクリップボードやバックアップは別途管理してください。

## プロジェクト

[変更履歴](CHANGELOG.md) · [開発とリリース手順](CONTRIBUTING.md) · [行動規範](CODE_OF_CONDUCT.md) · [セキュリティポリシー](SECURITY.md)

## ライセンス

[MIT License](LICENSE) · [使用ライブラリと謝辞](THIRD_PARTY_NOTICES.md)

## English

Hikae is a Japanese-language clipboard manager for macOS and Windows. Press **Shift+Command+V** on Mac or **Ctrl+Shift+V** on Windows. Type to search, then press Enter to paste. Image OCR and Japanese reading lookup run locally. Clipboard history is stored unencrypted. Pause capture before copying secrets.

[Downloads](https://github.com/hiromame-s46/Hikae/releases) include platform-specific assets when available. Mac builds are ad-hoc signed and not notarized. Windows installers are unsigned. Report vulnerabilities [privately](https://github.com/hiromame-s46/Hikae/security/advisories/new).
