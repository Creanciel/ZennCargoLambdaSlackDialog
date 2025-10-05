# ZennCargoLambdaSlackDialog

Slack から Cargo Lambda 経由でダイアログを出すサンプル

## How to use

0. Ready

    Docker と Node は必要

1. Build

    `/app` の コードを Docker でビルドする。aarch の musl ビルドを行う。

    ```sh
    ./slack_dialog.sh build
    ```

2. cdk diff

    cdk diff で差分を確認する。

    ```sh
    export AWS_ACCOUNT_ID=000000000000

    ./slack_dialog.sh cdk-diff
    ```

3. cdk deploy

    cdk deploy でデプロイする。

    ```sh
    export AWS_ACCOUNT_ID=000000000000

    ./slack_dialog.sh cdk-deploy
    ```
