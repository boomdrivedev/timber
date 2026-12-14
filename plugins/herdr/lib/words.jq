# The pane's words: how each document the serving process answers, and
# each answer in the one form, is rendered, as lines {text, row}, row
# naming the row of every repository a line belongs to. It formats; it
# never counts, takes a head from a chain, compares versions or turns
# one answer into another (every-surface-renders-the-one-cores-answer).

# A text as the frame shows it: control characters, which would move the
# pane's cursor, taken out, and a tab a space.
def clean: tostring | gsub("\t"; " ") | gsub("[[:cntrl:]]"; "");

# A moment, in seconds since the Unix epoch, in UTC as the core names one.
def utc: if type == "number" then todate else clean end;

# A digest shown short: its algorithm and the first 12 of its hex; the
# whole digest is in the JSON.
def short: if type == "string" and test("^[a-z0-9]+:[0-9a-f]{13,}$")
  then split(":") | "\(.[0]):\(.[1][0:12])" else clean end;

# A revision shown short: its first 12 hex.
def rev: if type == "string" and test("^[0-9a-f]{13,}$") then .[0:12] else clean end;

def pad($n): . + ((" " * ($n - length)) // "");

def name_of: "\(.owner | clean)/\(.name | clean)";

# The seam and the profile that answered, as the core shows them: a
# seam's JSON word with its underscore a space, `drive_store` the drive
# store.
def source_words: "the \(.seam | clean | gsub("_"; " ")) (\(.profile | clean))";

# A value of a refusal's why: text as it is, a digest short, none for
# nothing, a list joined, and an object's fields each named, a moment
# in UTC.
def plain: if type == "string" then short
  elif . == null then "none"
  elif type == "array" then (if length == 0 then "none" else map(plain) | join(", ") end)
  elif type == "object" then [to_entries[]
    | "\(.key | gsub("_"; " ")) \(if (.key == "at" or .key == "fetched") and (.value | type) == "number" then .value | utc else .value | plain end)"]
    | join(", ")
  else tostring end;

# Why the source refused, as the core's answer names it: its kind, then
# each of its fields; a refusal that names nothing beyond the source's
# words says only that it refused
# (absent-refused-and-unreadable-are-three-answers).
def why_words: if . == "said" then "it refused"
  elif type == "string" then gsub("_"; " ")
  elif type == "object" and length == 1 then to_entries[0] | "\(.key | gsub("_"; " ")): \(.value | plain)"
  else plain end;

# An answer that is not a value, as lines: $lead, then its own leading
# word, absent, refused or unreadable, and what it was, then the
# source's own words verbatim, a line of the frame each, under $indent
# (absent-refused-and-unreadable-are-three-answers).
def not_lines($lead; $indent):
  .answer as $kind | (.[$kind] // {}) as $not
  | (if $kind == "absent" then "absent — \($not.source | source_words) holds no \($not.what | clean)"
     elif $kind == "refused" then "refused — \($not.source | source_words) refused: \($not.why | why_words)"
     elif $kind == "unreadable" then "unreadable — \($not.source | source_words) could not read \($not.what | clean)"
     else "an answer of no kind timber gives: \(tojson | clean)" end) as $first
  | [{text: $lead + $first}]
    + [($not.said // null) | strings | rtrimstr("\n") | split("\n") | .[] | {text: "\($indent)  \(clean)"}];

# The installations' four counts under their four words
# (status-reads-what-an-environment-runs-from-its-reports).
def count_words:
  "\(.converged) running what they should · \(.behind) behind · \(.waiting) waiting on a person · \(.unreadable) cannot be read";

def installations_lines($lead; $indent):
  if .answer == "ok" then [{text: $lead + (.value | count_words)}] else not_lines($lead; $indent) end;

# A row's head inline: its component, its channel, and the version it is
# at, empty, or the leading word of its own answer.
def head_inline:
  "\(.component | clean) \(.channel | clean) "
  + (.at | if .answer != "ok" then .answer
     elif .value.state == "at" then .value.version | clean
     elif .value.state == "empty" then "empty"
     else .value | tojson | clean end);

# One repository's row, numbered $n, the cursor's mark where it is on
# it: its channels' heads, each head that is not a value said beneath
# it, and its installations' counts or the answer in their place.
def row_lines($n; $cursor; $width):
  .value as $r
  | "\(if $cursor == $n then "▸" else " " end) [\($n)] \($r.repository | name_of | pad($width))  " as $lead
  | (if $r.heads.answer == "ok" then
      $r.heads.value as $heads
      | [{text: $lead + (if ($heads | length) == 0 then "no channel declared" else $heads | map(head_inline) | join(" · ") end)}]
        + [$heads[] | . as $h | select(.at.answer != "ok") | .at | not_lines("      \($h.component | clean) \($h.channel | clean): "; "      ")[]]
    else $r.heads | not_lines($lead; "      ") end)
  + ($r.installations | installations_lines("      installations: "; "      "))
  | map(. + {row: $n});

# Every repository the host knows, one row each in the process's order;
# a row that is not a value is said where its number would be, and has
# none, since it names no repository to open.
def every($cursor):
  if .answer != "ok" then [{text: "timber · every repository on this host"}, {text: ""}] + not_lines(""; "")
  else .value as $v
  | ($v.repositories | length) as $count
  | ([$v.repositories[] | select(.answer == "ok") | .value.repository | name_of | length] | max // 0) as $width
  | [{text: "timber · \(if $count == 0 then "no repository" elif $count == 1 then "1 repository" else "\($count) repositories" end) · as of \($v.asked_at | utc)"}, {text: ""}]
    + if $count == 0 then
        [{text: "This host knows no repository yet. A repository appears once a timber"},
         {text: "command run in a checkout of it names it, as timber status --page does."}]
      else
        reduce $v.repositories[] as $r ({n: 0, lines: []};
          if $r.answer == "ok" then (.n + 1) as $n | .n = $n | .lines += ($r | row_lines($n; $cursor; $width))
          else .lines += ($r | not_lines("  "; "    ")) end)
        | .lines
      end
  end;

# The repositories every repository's rows open, in their numbers' order.
def openable: if .answer == "ok" then .value.repositories[] | select(.answer == "ok") | .value.repository | name_of else empty end;

# How the landing read the branch's head: nothing said where it read
# itself; where it read the host's copy, when that was fetched and the
# remote's words.
def landing_lines:
  if type == "object" and has("kept") then
    [{text: "landing: as last fetched \(.kept.at | utc)"}] + [.kept.said | strings | rtrimstr("\n") | split("\n") | .[] | {text: "  \(clean)"}]
  else [] end;

# How a channel moves, as the command line says it, from the channel's
# `policy`, `bound_to` and `prereleases`: its policy, then its binding,
# then its prereleases.
def moves_words: (if .policy != null then ", \(.policy | clean)" else "" end)
  + (if .bound_to != null then ", bound to \(.bound_to | clean)" else "" end)
  + (if .prereleases == true then ", prereleases too" else "" end);

# A chain read as the host last read it says when, the source's words
# beneath.
def read_words: if type == "object" and has("kept") then ", as last read \(.kept.at | utc)" else "" end;
def read_lines: if type == "object" and has("kept") then [.kept.said | strings | rtrimstr("\n") | split("\n") | .[] | {text: "    \(clean)"}] else [] end;

# One promotion of a chain: the version it moved the channel to and
# from, who asked, when, and its claim
# (a-promotion-is-in-the-ledger-before-the-channel-reads-as-moved).
def promoted_line:
  .[0] as $claim | .[1]
  | {text: "  ← \(.to.version | clean)\(if .from == null then ", the first" else " from \(.from.version | clean)" end), asked by \(.asked_by | clean) at \(.at | utc), claim \($claim | short)"};

# The notes of every version a channel's chain moved it to, newest first
# as its chain is shown, each by its version and index: as rendered, or
# why they cannot be
# (a-versions-notes-are-rendered-by-the-version-rules-tool).
def logged_lines:
  [(. // []) | reverse | .[]
   | "  notes of \(.version | clean) \(.index | short)" as $lead
   | (.notes | if .answer == "ok" then [{text: "\($lead):"}] + [.value | strings | rtrimstr("\n") | split("\n") | .[] | {text: "    \(clean)"}]
      else not_lines("\($lead): "; "  ") end)
   | .[]];

# One channel as the policy declares it and its chain puts it: its
# version and index, or empty, or its own answer; then its chain newest
# first, and its versions' notes
# (a-versions-notes-are-rendered-by-the-version-rules-tool).
def channel_lines:
  "\(.channel.name | clean)\(if .channel.component == null then "" else " (\(.channel.component | clean))" end)" as $name
  | moves_words as $moves
  | (.notes | logged_lines) as $logged
  | (.at
  | if .answer != "ok" then not_lines("\($name) "; "")
    elif .value.state == "empty" then [{text: "\($name) empty\($moves)\(.value.read | read_words)"}] + (.value.read | read_lines)
    elif .value.state == "at" then
      .value as $at
      | [{text: "\($name) \($at.head.to.version | clean) \($at.head.to.index | short)\($moves)\($at.read | read_words)"}]
        + ($at.read | read_lines)
        + [($at.chain // []) | reverse | .[] | promoted_line]
    else [{text: "\($name) \(.value | tojson | clean)"}] end)
  + $logged;

# A channel's head where an installation's line names it: a version and
# its index, or empty.
def head_words: if .state == "at" then "\(.version | clean) \(.index | short)"
  elif .state == "empty" then "empty" else tojson | clean end;

# An installation's state as the core answers it: running what it should,
# behind, waiting on a person, or cannot be read
# (status-reads-what-an-environment-runs-from-its-reports).
def state_words: if .answer != "ok" then "cannot be read"
  elif .value == "converged" then "running what it should"
  elif .value == "behind" then "behind"
  elif .value == "waiting" then "waiting on a person"
  else .value | tojson | clean end;

# The versions between what an installation that is behind runs and what
# it should, each by its version and its tag's revision with its notes
# beneath, as rendered, or why they cannot be
# (a-versions-notes-are-rendered-by-the-version-rules-tool).
def between_lines:
  if . == null then []
  elif .answer != "ok" then not_lines("  versions between: "; "  ")
  else .value as $b
  | (if $b.direction == "back" then "back, the versions whose changes it leaves" else "ahead, the versions between" end) as $which
  | if ($b.versions | length) == 0 then [{text: "  \($which): none"}]
    else [{text: "  \($which):"}]
      + [$b.versions[]
         | "  notes of \(.version | clean) at \(.revision | rev)" as $lead
         | (.notes | if .answer == "ok" then [{text: "\($lead):"}] + [.value | strings | rtrimstr("\n") | split("\n") | .[] | {text: "    \(clean)"}]
            else not_lines("\($lead): "; "  ") end)
         | .[]]
    end
  end;

# One installation: its state and the channel it follows; what it runs
# and since when, saying where its reports were read as last fetched, or
# why it cannot be read; what it should run, said once with what it runs
# where the two are one answer; what its channel moves on; a reason its
# state gives that no line above says; and beside one that is behind the
# versions between
# (an-environment-that-waits-converges-only-by-a-promotion,
# status-reads-what-an-environment-runs-from-its-reports,
# a-versions-notes-are-rendered-by-the-version-rules-tool).
def installation_lines:
  . as $e
  | [{text: "\($e.installation | clean) \($e.state | state_words) · follows \($e.component | clean) \($e.channel | clean)"}]
  + (if $e.runs.answer != "ok" and $e.runs == $e.should then $e.runs | not_lines("  runs and should run: "; "  ")
     else
       ($e.runs | if .answer == "ok" then
         .value as $r
         | [{text: "  runs \($r.version | clean) \($r.index | short) since \($r.converged_at | clean)\($r.read | if type == "object" and has("kept") then ", reports as last fetched \(.kept.at | utc)" else "" end)"}]
           + ($r.read | read_lines)
       else not_lines("  runs: "; "  ") end)
       + ($e.should | if .answer == "ok" then [{text: "  should run \(.value | head_words)"}] else not_lines("  should run: "; "  ") end)
     end)
  + ($e.moves_on | if . == null then []
     elif .by == "asking" then
       "  waits on \(if ($e.approvers | length) == 0 then "any member that may claim a promotion" else $e.approvers | map(clean) | join(" or ") end) for \(.bound_to | clean)" as $lead
       | (.at | if .answer == "ok" then [{text: "\($lead) at \(.value | head_words)"}] else not_lines("\($lead): "; "  ") end)
     elif .by == "reports" then [{text: "  after \(.after | map(clean) | join(", "))"}]
     else [{text: "  moves on \(tojson | clean)"}] end)
  + (if $e.state.answer != "ok" and $e.state != $e.runs and $e.state != $e.should and $e.state != ($e.moves_on.at // null)
     then $e.state | not_lines("  "; "  ") else [] end)
  + ($e.between | between_lines);

# Every installation of a repository's answer, each beneath the counts
# (status-reads-what-an-environment-runs-from-its-reports).
def installation_list:
  if .answer == "ok" then [(.value.installations // [])[] | installation_lines[]] else [] end;

# One version this host published, and its notes or why they cannot be
# rendered (a-versions-notes-are-rendered-by-the-version-rules-tool).
def published_lines:
  if .answer != "ok" then not_lines("published on this host: "; "")
  elif (.value.components | length) == 0 then [{text: "published on this host: none"}]
  else [{text: "published on this host:"}]
    + [.value.components[] | .component as $c | .versions[]
       | [{text: "  \($c | clean) \(.version | clean) (\(.tag | clean)) from \(.revision | rev) on \(.branch | clean): index \(.index | short) in \(.store | source_words)"}]
         + (.notes | if type == "object" and .answer == "ok" then [.value | strings | rtrimstr("\n") | split("\n") | .[] | {text: "    \(clean)"}]
            elif type == "object" then not_lines("    notes: "; "    ")
            else [] end)
       | .[]]
  end;

# A source's own words, verbatim, a line of the frame each, under
# $indent.
def said_lines($indent): strings | rtrimstr("\n") | split("\n") | .[] | {text: "\($indent)\(clean)"};

# The drive the document $d was read from and its store, then the
# store's sync as the drive store gives it, as `timber status` says them: no
# backend; or whether it is connected and how many events wait to go,
# with its last failure, the cloud's refusal of its token and of a push,
# each with when and its own words; or the sync's own answer
# (a-refused-push-waits-on-its-copy-and-is-shown).
def store_lines($d):
  (if $d.drive == null then "the drive's store"
   else "drive \($d.drive | clean), store \($d.store | clean)" end) as $named
  | if .answer != "ok" then [{text: $named}] + not_lines("  "; "  ")
    elif .value.sync == "no_backend" then [{text: "\($named): no backend"}]
    else .value as $c
    | [{text: "\($named): \(if $c.connected then "connected" else "not connected" end), \($c.waiting) \(if $c.waiting == 1 then "event" else "events" end) waiting to go"}]
      + (if $c.last_error == null then [] else
          [{text: "  last failed \($c.last_error.at | utc)"}] + [$c.last_error.words | said_lines("  ")] end)
      + (if $c.token_refusal == null then [] else
          [{text: "  the cloud refuses the token"}] + [$c.token_refusal | said_lines("  ")] end)
      + (if $c.push_refusal == null then [] else
          [{text: "  the cloud refuses a push of \($c.push_refusal.event | clean), since \($c.push_refusal.since | utc)"}]
          + [$c.push_refusal.reason | said_lines("  ")] end)
    end;

# One repository whole, as the process answers it at its path, what
# `timber status --json` prints in its checkout: the branch and the
# landed revision its policy was read at, each channel, the drive's
# store and its sync, the installations' counts and every installation,
# and what this host published.
def one($repo):
  if .answer != "ok" then [{text: $repo}, {text: ""}] + not_lines(""; "")
  else . as $d | .value as $o
  | (if $o.channels.answer == "ok" then
      [{text: "\($repo) · \($o.branch | clean) at \($o.channels.value.revision | rev), as of \($o.asked_at | utc)"}]
      + ($o.channels.value.landing | landing_lines)
      + [{text: ""}]
      + (if ($o.channels.value.channels | length) == 0 then [{text: "The policy declares no channel."}]
         else [$o.channels.value.channels[] | channel_lines[]] end)
    else
      [{text: "\($repo) · \($o.branch | clean), as of \($o.asked_at | utc)"}, {text: ""}]
      + ($o.channels | not_lines("channels: "; ""))
    end)
  + [{text: ""}] + ($o.sync | store_lines($d))
  + [{text: ""}] + ($o.installations | installations_lines("installations: "; ""))
  + ($o.installations | installation_list)
  + [{text: ""}] + ($o.published | published_lines)
  end;

# The lines of a frame that fit $height, its footer's two kept out of
# them, from $top, moved so the rows of $focus, the cursor's, are drawn;
# every line where $height is null. The top drawn beside them.
def fit($height; $top; $focus):
  . as $lines | length as $n
  | if $height == null then {top: 0, lines: $lines}
    else ([$height - 2, 1] | max) as $room
    | ([([$top, $n - $room] | min), 0] | max) as $t
    | (if $focus == null then $t
       else [$lines | to_entries[] | select(.value.row == $focus) | .key] as $at
       | if ($at | length) == 0 then $t
         elif $at[0] < $t then $at[0]
         elif ($at | last) >= $t + $room then ([($at | last) - $room + 1, $at[0]] | min)
         else $t end
       end) as $top
    | {top: $top, lines: $lines[$top:$top + $room]}
    end;
