#!/bin/bash -e
this_directory="$(cd $(dirname ${BASH_SOURCE:-$0}); pwd)"
application_directory="$this_directory/app"
docker_directory="$this_directory/docker"
cdk_directory="$this_directory/cdk"

_build() {
  cd "$docker_directory"

  docker compose \
    --project-name slack-dialog-lambda \
    --file 'compose.yaml' \
    up --detach cargo-lambda

  build_comand='cargo lambda build --release --target aarch64-unknown-linux-musl --output-format zip'

  docker compose \
    --project-name slack-dialog-lambda \
    --file 'compose.yaml' \
    exec cargo-lambda \
    /bin/bash -c "$build_comand"

  docker compose \
    --project-name slack-dialog-lambda \
    --file 'compose.yaml' \
    down

  # docker compose \
  #   --project-name slack-dialog-lambda \
  #   --file 'compose.yaml' \
  #   down \
  #   --volumes \
  #   --rmi local \
  #   --remove-orphans
}

_cdk_diff() {
  if [ -z "$AWS_ACCOUNT_ID" ]; then
    echo "AWS_ACCOUNT_ID is undefined" >&2
    exit 1
  fi

  cd "$cdk_directory"

  npm install --quiet
  npm run cdk diff
}

_cdk_deploy() {
  if [ -z "$AWS_ACCOUNT_ID" ]; then
    echo "AWS_ACCOUNT_ID is undefined" >&2
    exit 1
  fi

  cd "$cdk_directory"

  npm install --quiet
  npm run cdk deploy
}

_help() {
  cat <<HELP
slack_dialog.sh
HELP
}

_exec() {
  command="$1"
  [ $# -gt 0 ] && shift
  case "$command" in
    build) _build;;
    cdk-diff | cdk_diff) _cdk_diff;;
    cdk-deploy | cdk_deploy) _cdk_deploy;;
    *) _help && exit 0
  esac
}

_exec "$@"
