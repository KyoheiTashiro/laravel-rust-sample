# laravel-rust-sample

添付ファイル付きのメモアプリです。Laravel for Rust と Inertia、React で作ったサンプルで、Docker Compose だけで動きます。ホストに Rust や Node.js を入れる必要はありません。

## 起動

```sh
make init
```

## URL

| 用途 | URL | 補足 |
| --- | --- | --- |
| アプリ | http://localhost:8088 | メール `test@example.com`、パスワード `password` でログインする |
| Mailpit | http://localhost:8025 | メモ作成時の通知メールが届く |
| Jaeger | http://localhost:16686 | リクエストやジョブのトレースを見る。Service で `Memo` を選ぶ |
| RustFS | http://localhost:9001 | アクセスキー `memo-admin`、シークレットキー `memo-secret` |

添付ファイルは RustFS の `memo` バケットに保存されます。MySQL と Redis のポートはホストに公開していません。

## make コマンド

| コマンド | 内容 |
| --- | --- |
| `make init` | 初回セットアップと起動 |
| `make up` | イメージを再ビルドし、マイグレーションを実行して起動する。コードを変更したときもこれを使う |
| `make dev` | サービスを起動し、Vite 開発サーバーを前面で動かす。再ビルドとマイグレーションはしない |
| `make migrate` | マイグレーションだけを実行する |
| `make seed` | デモユーザーを登録し、メモが 25 件になるまでサンプルを追加する。何度実行しても 25 件を超えない |
| `make down` | 停止する。データは残る |
| `make clean` | 停止し、データベースと添付ファイルも削除する |
| `make logs` | `app` と `worker` のログを表示する |
| `make test` | テストを実行する。`make test ARGS=notes` のように名前で絞り込める。初回は依存クレートのビルドに時間がかかる |
| `make app` | `app` コンテナに入る |
| `make mysql` | MySQL に接続する |
| `make redis` | Redis に接続する |

## フロント開発

```sh
make dev
```

`resources/js` の変更が再ビルドなしで反映されます。Ctrl+C で Vite だけが止まります。Rust 側を変更したときは `make up` を実行します。

## 構成

| サービス | 役割 |
| --- | --- |
| `nginx` | リバースプロキシ。ビルド済みアセットを圧縮と長期キャッシュ付きで配信し、それ以外を `app` へ転送する |
| `app` | Laravel for Rust のアプリ本体 |
| `worker` | キューワーカー。通知メールを送信する |
| `scheduler` | スケジューラー。毎分スケジュールを確認し、週次ダイジェストを起動する |
| `mysql` | データベース |
| `redis` | セッション、キャッシュ、キュー |
| `rustfs` | 添付ファイルの保存先。S3 互換 |
| `rustfs-init` | 起動時に一度だけ `memo` バケットを作成する |
| `mailpit` | 開発用のメール受信箱 |
| `jaeger` | トレースの保存と表示。`app`、`worker`、`scheduler` が OpenTelemetry で送る。データはメモリ上にあり、再起動で消える |
| `vite` | Vite 開発サーバー。`make dev` のときだけ起動する |

SMTP 送信は `src/support/smtp.rs` の自作トランスポートで行っています。TLS と認証には対応していないため、Mailpit 以外の宛先には使えません。
