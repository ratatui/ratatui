#!/usr/bin/env bash
# Keeps one GitHub issue in sync with the latest result of a scheduled check.
#
# Usage: sync-tracking-issue.sh <title> <result> <body-template> [<output-file>]
#
#   title          The issue title. Only an open issue with exactly this title is touched.
#   result         success closes the issue, failure opens or updates it, and anything else (error,
#                  skipped, cancelled) leaves it as it is.
#   body-template  Markdown for the issue body. $SHA, $RUN_URL and $EVENT are filled in.
#   output-file    Optional check output, appended to the body in a text block.
#
# Needs GH_TOKEN and GH_REPO for gh, and SHA, RUN_URL and EVENT for the messages. In GitHub Actions
# it also writes what it did to the job summary and annotates the run.
set -euo pipefail
# Also stop when a command fails inside $(...), such as the issue lookup.
shopt -s inherit_errexit

main() {
  if [ $# -lt 3 ]; then
    usage
  fi
  title=$1
  result=$2
  template=$3
  output=${4:-}
  : "${SHA:?set SHA to the commit being checked}"
  : "${RUN_URL:?set RUN_URL to the workflow run}"
  : "${EVENT:?set EVENT to the event that started the run}"

  echo "::group::Find the open issue titled \"$title\""
  issue=$(find_issue)
  echo "::endgroup::"
  case $result in
  success) close_issue ;;
  failure) open_or_update_issue ;;
  *) leave_issue ;;
  esac
}

usage() {
  echo "Usage: $0 <title> <result> <body-template> [<output-file>]" >&2
  exit 2
}

# Prints the URL of the open issue titled exactly $title, or nothing. The search is fuzzy, so keep
# only an exact title match. Otherwise an unrelated issue that mentions the title could be changed.
find_issue() {
  TITLE="$title" gh issue list --state open --search "\"$title\" in:title" --limit 100 \
    --json title,url --jq 'map(select(.title == env.TITLE)) | .[0].url // empty'
}

close_issue() {
  if [ -z "$issue" ]; then
    add_to_summary "**$title**: passing, no open issue."
    return
  fi
  # GitHub links a bare commit SHA, and the commit page names the pull request it came from.
  gh issue close "$issue" --comment "Passing again as of $SHA ($EVENT run): $RUN_URL"
  add_to_summary "**$title**: passing again, closed $issue"
}

# Repeat failures edit the issue body instead of commenting, so an ongoing failure doesn't notify
# everyone watching the repository each day.
open_or_update_issue() {
  body=$(mktemp)
  render_body > "$body"
  if [ -n "$issue" ]; then
    gh issue edit "$issue" --body-file "$body"
    add_to_summary "**$title**: still failing, updated $issue"
  else
    # gh prints the new issue's URL.
    issue=$(gh issue create --title "$title" --label "Type: Maintenance" --body-file "$body")
    add_to_summary "**$title**: failing, opened $issue"
  fi
  echo "::error title=$title::Tracking issue: $issue"
}

leave_issue() {
  add_to_summary "**$title**: result was '$result', so the tracking issue was left as it is."
  echo "::warning title=$title::The check didn't finish (result '$result')." \
    "The tracking issue was left as it is."
}

render_body() {
  # List the variables so that any other $ in the template stays as written.
  # shellcheck disable=SC2016
  envsubst '$SHA $RUN_URL $EVENT' < "$template"
  if [ -n "$output" ]; then
    # Check output can contain ``` blocks, so fence with ~~~~.
    echo
    echo '~~~~text'
    print_truncated "$output"
    echo '~~~~'
  fi
}

# Prints a file, cut to stay well under GitHub's issue body limit. A cut drops the last, partial
# line, so it never splits a UTF-8 character.
print_truncated() {
  local limit=50000
  if [ "$(wc -c < "$1")" -le "$limit" ]; then
    cat "$1"
    echo
  else
    head -c "$limit" "$1" | sed '$d'
    echo "[output truncated, see the run for the rest]"
  fi
}

# Prints a line, and adds it to the run's summary page when there is one.
add_to_summary() {
  echo "$1"
  if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
    echo "$1" >> "$GITHUB_STEP_SUMMARY"
  fi
}

main "$@"
