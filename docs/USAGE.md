---
layout: default
title: subx manual
---

# subx — User Manual

> Single binary for the full fansub pipeline: extract, clean, retime,
> translate, QC, and mux.
> Requires `ffmpeg` + `ffprobe` on `PATH` (or next to `subx.exe`). `sync` on a
> video, `extract --fonts/--chapters` and `encode` also need MKVToolNix
> (`subx tools check` shows what is missing).

- [Install](#install)
- [Typical workflows](#typical-workflows)
- [Command reference](#command-reference)
- [Configuration](#configuration) (profiles can also be edited in `subx tui`)
- [Translate engines in depth](#translate-engines-in-depth)
- [Troubleshooting](#troubleshooting)

Global flags (every command): `--config <FILE>`, `-v` (repeatable for debug),
`-q` (errors only), `-h/--help`, `-V/--version`. Exit code is `0` on success,
non-zero with an error message otherwise.

## Install

```powershell
cargo install --path .      # via cargo (run at the repo root)
cargo build --release       # or binary at target/release/subx.exe
```

Prebuilt archives (`subx-<version>-<target>.zip` / `.tar.xz` with `SHA256SUMS`)
are on the Releases page for Windows x64/arm64 and Linux x64/arm64 (static), and
for macOS on Apple Silicon in the releases whose macOS build succeeded; unpack
and put `subx` on `PATH`, then keep it current with `subx self-update` (see
[`self-update`](#self-update--update-subx-itself)). HTTPS servers are checked
against the certificates the system trusts, so a minimal Linux needs its
`ca-certificates` package.
On Arch Linux, `paru -S subx-bin` installs the same static binary from the AUR
as `/usr/bin/subx` (with `ffmpeg`; `mkvtoolnix-cli` and `yt-dlp` are optional
dependencies); update it through the AUR helper, not `self-update`, and keep
`subx.toml` in the working directory or pass `--config` (examples in
`/usr/share/doc/subx-bin/`).
Or from the repo root: `make build-release`, `make check`, `make install`.
`ffmpeg` via `winget install ffmpeg` / `scoop install ffmpeg`;
`yt-dlp` (for `fetch`) via `winget install yt-dlp`; MKVToolNix is on `PATH` or,
on Windows x64, `subx tools install mkvmerge`.

## Typical workflows

### One episode, subtitle release

```powershell
subx probe "Ep01.mkv"                                  # inspect first (metadata below)
subx extract "Ep01.mkv" --audio                        # subs/ + audio/ beside it
subx clean subs out -r --shift-ms -1500                # -r walks subs/<lang>/
subx filter out -k opening -k ending                   # drop recap/credit lines
subx translate out out-id --engine ai --from en --to id --dry-run   # cost estimate
subx translate out out-id --engine ai --from en --to id --glossary ore=aku
subx stats out-id --cps 20                             # QC: speed, overlaps
subx mux --video "Ep01.mkv" --subs "out-id\Ep01.id.ass" -o "Ep01_SUBX.mkv"
```

### Whole season at once

```powershell
subx extract "Season1" -j 8
subx clean "Season1\subs" "Season1\out" -r
subx translate "Season1\out" "Season1\id" --engine ai --from en --to id
subx mux --batch-dir "Season1" --out-dir "Season1_muxed" --title "MyFansub"
```

### Fix the timing of subtitles

```powershell
subx sync "Ep01.mkv" --dry-run                         # measure the subtitles inside the video, write nothing
subx sync "Ep01.mkv" --in-place                        # fix them in the file
subx sync "Ep01.id.srt" "Ep01.mkv"                     # an external subtitle with its video -> Ep01.id.synced.srt
subx sync "Season1" --dry-run                          # a whole folder of videos: look first,
subx sync "Season1" --in-place                         # then fix what is off and skip the rest
```

## Command reference

### `probe` — full media metadata

```
subx probe <FILE> [--json]
```

Prints container format (duration, size, bitrate, tags), per-stream details
(video: resolution/fps/pixel format; audio: sample rate/channels; subtitles:
language + title), disposition flags (`[default]`/`[forced]`), chapters, and
file tags. `--json` dumps raw ffprobe JSON for scripting.

### `extract` — subtitles (+ audio) out of video

```
subx extract <FILE|FOLDER> [--out subs] [-j 8] [--ext mkv,mp4,mka] [--overwrite]
                        [--audio] [--audio-out audio]
                        [--fonts] [--fonts-out fonts] [--chapters] [--chapters-out chapters]
```

- Takes one video file or a folder of videos. A single file is read as it is
  (whatever its extension) and the default output folders (`subs`, `audio`,
  `fonts`, `chapters`) are created beside it.
- Probes every video with ffprobe; Indonesian (`id`) goes to the output root,
  other languages to `<out>/<lang>/` as `<name>.S<index>[.<title>].<lang>.<ext>`.
- `--audio` also copies audio tracks (no re-encode) to `--audio-out` as
  `<name>.A<index>.<lang>.<ext>` (`.m4a`, `.mp3`, `.flac`, …, fallback `.mka`).
- Filenames are Windows-sanitized and length-capped; existing files are skipped
  unless `--overwrite`. Image subtitles (PGS/DVD) are copied as `.sup` — they
  cannot be cleaned or translated (no text layer).
- `--fonts` pulls the font attachments of MKV sources (via `mkvextract`) into
  one folder, deduplicated by content across the whole season (same bytes
  under any name are written once); `--chapters` writes `<name>.xml` and the
  simple `<name>.txt` chapter list. Both need MKVToolNix (`subx tools check`).

### `fonts` — are the fonts there?

```
subx fonts <ASS|FOLDER> [--fonts-dir DIR] [--no-system] [--json]
```

Reads every `Style:` font and `\fn` override in the scripts (folders are
searched recursively), then reports each family as `attached` (found in
`--fonts-dir`, default `fonts/` next to the input), `system` (installed in the
OS font folders) or `MISSING`, with the scripts that use it. Font files are
matched by the names inside them (family, full and typographic names of TTF,
OTF and TTC), not by file name. Exit code `1` when anything is missing, so it
works as a pre-mux check.

### `clean` — scrub ASS, keep karaoke

```
subx clean <IN> [OUT] [--keep-karaoke] [--drop-junk] [--font Arial]
             [--shift-ms 0] [--in-place] [--dialogue-only] [-r]
```

- Keeps vertical karaoke verbatim (style `Karaoke`), strips visual tags,
  drawings, junk credits and empty lines from normal dialogue (style `Default`),
  and rebuilds the header in one font. `-r` recurses (needed after `extract`).
- Typesetting is left out: every line ends up in one style at the bottom of the
  screen, so per-letter opening and ending effects, signs drawn frame by frame
  and stacked romaji layers would pile up over the dialogue. Only the spoken
  lines (the same selection as `--dialogue-only`) and the karaoke stay: a script
  of 13,000 events came out as its 372 spoken lines.
- `--shift-ms` retimes in the same pass.
- Identical lines are collapsed (same time, layer, text and position; the
  report counts them as `duplicates dropped`).
- `--dialogue-only` keeps just the spoken lines, exactly as written. Each line
  keeps its own style and tags (italic thoughts, narration, top-positioned
  text), and the styles in use are carried over into the new header with their
  font replaced by `--font`; the original play resolution stays. Dropped:
  karaoke, letter-sized effect fragments, typesetting stacked several lines
  deep, junk lines and duplicates. It is more lenient than the selection `sync`
  times against (see below): a small style (narration, flashback, signs) or a
  song translation is kept rather than risk a lost line. Titles stay too: a
  line drawn in several layers (a title card with its glow and gradient strips)
  counts once, and a style is stacked only beyond four different lines at once,
  so a "next episode" card or a title with its subtitle is kept. One 12.7 MB
  script of 84,747 events became 41 KB and 359 lines. With `--in-place` it
  cannot be undone.
- `<IN>` is one file or a folder, and `[OUT]` is optional: without it each
  result is a `<name>.clean.ass` copy next to its input, so the original is
  never touched (`subx clean .`). `[OUT]` names a file or a folder (mirroring
  the input layout), and `--in-place` overwrites the input and ignores `[OUT]`.
  `.clean` copies from an earlier run are skipped by folder runs. A folder with
  no `.ass` directly inside it says so and points at `-r`.

### `shift` — retime + drop empties

```
subx shift <IN> [OUT] --shift-ms -1500 [--no-clean] [--keep-tag-only]
             [--in-place] [-r] [--ext .srt,.ass,.ssa,.vtt]
```

Positive delays, negative advances (clamped at zero). By default, events
without visible text are deleted (tag-only events too, unless `--keep-tag-only`
or `--no-clean`). Like `clean`, `[OUT]` is optional: without it each result is a
`<name>.shifted.<ext>` copy next to its input, `--in-place` overwrites the
input, and folder runs mirror the input structure under a named `[OUT]`.

### `sync` — retime automatically

```
subx sync <VIDEO.mkv>                  # the subtitles inside the video
subx sync <SUBTITLE> <VIDEO>           # an external subtitle with its video
subx sync <FOLDER> [<VIDEO-FOLDER>]    # a whole season
             [-o OUT | --in-place] [--audio-lang jpn] [--audio-track N] [--sub-track N]
             [--max-shift 120] [--min-confidence 0.2] [--dry-run]
             [-r] [--ext .srt,.ass,.ssa,.vtt]
```

Like `shift`, but the offset is measured instead of typed: `sync` finds the one
time shift that lines the subtitle up with the audio and applies it (positive
delays, negative advances).

- **A video alone** (`.mkv`): the subtitle tracks already inside it are
  measured against the video's own audio, which is decoded once for all of
  them. The video is rewritten with `mkvmerge --sync`, so every stream,
  chapter and attachment is copied as it is: no re-encode, and the subtitle
  text is untouched. Tracks that are already in sync, below the confidence
  floor, or bitmap (PGS/VobSub) stay as they were; `--sub-track N` limits the
  run to one track (0 = first). Needs ffmpeg and MKVToolNix. Only Matroska
  files can be rewritten; another container can still be the reference audio
  of an external subtitle.
- **An external subtitle with its video:** the video's audio is the reference.
  Pass an already-timed subtitle instead of a video when the audio is
  music-heavy, or to carry the timing of a good release over to another release
  of the same episode. The result keeps the subtitle's own format.
- **A folder:** a folder of videos alone retimes the subtitles inside each one;
  a folder of subtitles plus a folder of videos pairs files by episode number
  (`Show - 01.ass` ↔ `Show - 01.mkv`; a video is preferred over a subtitle of
  the same episode). Files without a partner are listed and left alone.

The result goes to `<name>.synced.<ext>` next to the input (`Ep01.mkv` →
`Ep01.synced.mkv`) so the original is never touched; `-o` picks another path (a
folder for a folder run) and `--in-place` overwrites the input, which cannot be
undone. Everything is written through a temporary file, so an interrupted run
leaves no half file. `.synced` copies are skipped by folder runs.

A folder run is a batch fix: what is out of time is corrected, what is already
right is skipped and not rewritten, so large videos are not copied for nothing,
`-o` or not. Each video gets a status line, a line per subtitle track, and a
summary closes the run:

| Status | Meaning |
|---|---|
| `[OK]` | at least one track was retimed and the file written (`[DRY RUN]` with `--dry-run`) |
| `[IN SYNC]` | every measurable track is within 150 ms; nothing written |
| `[SKIPPED]` | no track had enough confidence, or all were bitmap or unreadable; nothing written |
| `[NO SUBTITLES]` | the video has no subtitle track |
| `[FAILED]` | something went wrong (the message follows); the other videos carry on |

The audio is the first track in `--audio-lang` (default `[encode] audio_lang`,
`jpn`), so a dub that comes first is not taken for the original; without such a
track it is the first one, with a warning when there are several.
`--audio-track N` (0 = first) picks one directly. The `Reference` line says which
track was used. Audio that starts later than the video keeps its delay.

What gets matched is where lines *start*: ffmpeg decodes that track, the moments
where the voice band suddenly gets louder are found, and the offset that puts the
most cue starts on those onsets wins. It is a plain energy measure, not a trained
detector, so a loud music or effects onset counts like a voice, but it keeps
working on dense, music-backed dialogue where an on/off speech detector calls
nearly everything speech.

Only dialogue cues take part. Ignored while matching, but still moved with the
rest: karaoke syllables (an Effect plus at most three characters of text),
drawings, events shorter than 250 ms (letter-sized effect fragments) or longer
than 20 s, styles stacked more than 1.5 deep (opening and ending effects pile up
romaji, kanji and translation lines 9 to 18 deep, where dialogue is about 1) and
styles with far less cue time than the main one (signs, opening and ending
lyrics). Time, not count: signs tracked frame by frame can be more numerous than
the dialogue without adding up to much.

The search covers ±`--max-shift` seconds (default 120) and moves every event by
the same amount: there is no split or frame-rate correction, so a subtitle for
a different cut of the episode only lines up where the cuts agree. Against audio,
cue starts are placed 120 ms (3 frames) before the speech onsets, as professional
subtitles are, because a line that comes up with the voice reads as late. The
onsets are good to about 100 ms, and offsets of up to 150 ms count as already in
sync. Signs (posters, papers, titles) move with the dialogue: when a release has
the two timed apart, the signs keep that difference, a few frames as a rule.

Every result carries a confidence from 0 to 1 (how far the best offset stands
out from chance) and the number of cue starts it was based on. Below
`--min-confidence` the file or track is **left alone**; a single-file run then
exits with an error and a folder run counts it as skipped. `0` always retimes.
`--dry-run` prints the offsets and writes nothing. When a file is refused
unexpectedly, `subx -vv sync <file> --dry-run` also prints the search statistics
(cue starts used, best offset, peak height over the background); that line is
the one to share.

### `filter` — delete keyword lines

```
subx filter <FOLDER> -k <regex>... [--ext ass,srt] [--dry-run]
```

Case-insensitive regexes (grep `-E` flavor) matched against visible text;
`--dry-run` only reports counts. Files are rewritten atomically.

### `mux` — merge it all back

```
subx mux --video V [--audio A...] [--subs S...] -o OUT.mkv [--title T]
subx mux --video V --hardsub S.ass -o OUT.mkv
subx mux --batch-dir DIR [--out-dir D] [--title T]
```

- Default softmux: stream copy (`-c copy`), source audio kept, subtitle language
  auto-tagged from filenames (`Ep01.id.ass` → `ind`).
- `--hardsub` burns one subtitle in (libx264 CRF 18) while other tracks still mux.
- `--batch-dir` muxes every video with its same-stem audio/subs (`Ep01.id.ass` for
  `Ep01.mkv`) to `<stem>.muxed.mkv`; when no same-stem file exists, files with the
  same episode number pair instead (`Show - 01.id.ass` for `[Grp] Show - 01 [BD].mkv`).

### `convert` — srt ↔ ass ↔ vtt

```
subx convert <IN> <OUT> [--fps N]
```

Target format comes from the output extension. Line breaks and tags are
remapped (`\n` ↔ `\N`, `{...}`/`<v>` stripped); timing is bit-identical.
`--fps` is reserved for frame-based formats (informational for now).

### `translate` — LibreTranslate or AI

```
subx translate <IN> <OUT> --from en --to id [--engine libre|ai]
                 [--url ...] [--model ...] [--base-url ...] [--api-key ...]
                 [--batch N] [--context 2] [--glossary src=dst...]
                 [--translate-karaoke] [--dry-run] [--rate-limit-ms 0] [--no-cache]
```

See [Translate engines in depth](#translate-engines-in-depth). File or folder
input; karaoke/effect lines are skipped unless `--translate-karaoke`;
`--dry-run` prints a size estimate and exits.

### `fetch` — subtitles via yt-dlp

```
subx fetch <URL> [--lang id] [--out Subs] [--format srt/ass]
```

Skips media download, writes `.srt`/`.ass` subs (incl. auto-subs) for videos
and playlists.

### `stats` — subtitle QC

```
subx stats <IN> [--cps 20] [--json]
```

Reports per file: event count, min/max durations, average/max reading speed
(CPS on visible text), lines over the limit, and overlapping cues.

### `encode` — batch-encode through StaxRip

```
subx encode <SOURCE> <DEST> [--engine native|staxrip] [--only 10-13]
              [--prefix "[GROUP]"] [--series S] [--tag "BD 480p AV1.Opus"]
              [--sub-lang id] [--embedded-sub-lang ind] [--audio-lang jpn]
              [--work-dir DIR] [--dry-run] [--allow-no-subs] [--replace-subs]
    staxrip:  [--template NAME] [--resolution 848x480] [--staxrip-dir DIR]
              [--timeout-min 120] [--allow-running]
    native:   [--profile NAME] [-j N] [--stall-min 5]
```

Two engines produce the same file. `native` (the default) runs ffmpeg, the
encoder and mkvmerge itself from a `[encode.profiles.*]` entry — no StaxRip
needed, episodes can run in parallel, every command line is logged, and on
the reference template its output is bit-identical to StaxRip's. `staxrip`
drives an installed StaxRip through its command line instead.

Windows only; needs StaxRip (its bundled MKVToolNix is used too). Every option
except `--only`, `--series`, `--timeout-min` and the switches defaults to the
`[encode]` section of `subx.toml` / `subx.local.toml` (`--staxrip-dir` to
`[tools] staxrip_dir`), so a configured machine runs with just
`subx encode <SOURCE> <DEST>`. The template and the StaxRip folder must be
given one way or the other. `<SOURCE>` is a folder, or one video (its
subtitles are then looked up in the video's folder). For every video:

1. Makes a work copy with mkvmerge: no embedded subtitles or fonts, only the
   `--audio-lang` track (video, chapters and timing untouched). A video whose
   only audio track is in another language keeps it, with a warning and no
   language check; an audio track with no language set is labelled
   `--audio-lang`, because StaxRip leaves such audio out.
2. Runs StaxRip through its command line: load `--template`, load the work copy,
   lock the target size, add the external `.ass/.ssa/.srt` files from `<SOURCE>`
   whose episode number matches (language from `<name>.id.ass`, first one default),
   set the target file, encode, exit.
3. Verifies the result with mkvmerge (size, one audio track in `--audio-lang`,
   subtitle count, no fonts); the work copy is deleted only when that passes.

- Output name: `<prefix> <series> - <NN> (<tag>).mkv` in `<DEST>`, with
  `S2 - 05` / `S2 - OVA 01` for an episode or OVA of a tagged season and
  `- OVA 01` / `- Movie 2` for the others. `--series` defaults to the name of the
  **`<DEST>` folder**, not of the source. Episodes whose output already exists are
  skipped (delete the file to redo one).
- Episode numbers come from file names, in this priority: `S01E09` (`S00E01` is
  an OVA), `OVA 2`, `SP 1`/`Special 1`, `Movie`/`Film`/`Gekijouban`, a season tag
  with the number after it (`Show S2 BD - 05`, season 2 and up), ` - 09`,
  `EP9`/`E09`, then the last standalone 1–3 digit number (so `480p`, `x265` and
  years never count); bracketed groups are ignored and `v2` revisions still pair.
  The `.S2.<title>.id` that `extract` appends is a stream index, not season 2, and
  is ignored too (also by `mux --batch-dir` and `sync`).
  `--only` takes comma-separated episodes and ranges: `--only 5,8-10,OVA 1-3,S2E1-3`.
- A folder with several seasons (`S01E01` … `S02E01` …) pairs with subtitles
  numbered straight through: season 2 continues after the last episode of season 1
  (`S02E01` is 13 after twelve episodes), so a subtitle called `S2 ... 01` or
  `... - 13` finds it. Untagged episodes next to a `S2` count as season 1. With a
  single season the numbers stay as they are. `--only 13` and `--only S2E1` both
  select it; the output is still named `S2 - 01`.
- A release that calls itself an OVA without a number (`S1 - 14 (OVA)`,
  `S2 OVA - 14`) is numbered `OVA 01`, `OVA 02`, … by season, then name, which is
  how OVA subtitles are numbered; `--only "OVA 2"` means this number. The output
  counts per season instead: `S1 - OVA 01`, `S2 - OVA 01`. An OVA with no season
  tag belongs to season 1 when that season is untagged as well; otherwise to the
  one season it continues (13 after a 12-episode season 3), or to none and comes
  last. A subtitle such as `14_OVA` goes with the OVA video numbered 14.
- Several subtitles of one episode are all added, in name order (the first is the
  default track); files with identical content are added once.
- An episode with no external subtitle uses the text subtitle inside the video
  in `--embedded-sub-lang` (default `ind`; `--sub-lang` counts too), extracted
  to the work folder; the track that is not forced comes first. Picture
  subtitles (PGS, VobSub) cannot be used. The plan shows `subs=1 (embedded)`.
- An episode with no subtitle at all (none in the folder, none inside the video)
  is announced, and unless it is a `--dry-run` you are asked `[y/N]` before
  anything is encoded; no answer (no terminal) is a no. `--allow-no-subs` skips
  the question for unattended runs.
- `--template` ignores case and punctuation (`Anime480p.AV1.Opus96` finds
  `Anime-480p.AV1.Opus96`). `--resolution` is passed to StaxRip because the
  template derives the height from the aspect ratio (848 → 476); an empty value
  keeps the template's size.
- Refuses to start while StaxRip is running (`Jobs.dat`/`Settings.dat` are shared)
  unless `--allow-running`. `--dry-run` prints the plan and the StaxRip command
  lines without touching anything.

#### Replacing subtitles without encoding again

```
subx encode <SOURCE> <DEST> --replace-subs [--dry-run]
```

Nothing is encoded. For every result that already exists in `<DEST>` and has
external subtitles in `<SOURCE>`, the subtitle tracks are swapped for those files
(mkvmerge remux, video and audio untouched, first subtitle default). Useful after
a subtitle was fixed or arrived later. The new file is written beside the result
as `<name>.mkv.subswap.tmp` and checked first: one video of the same size, one
audio track in the same language, the same chapters, the right number of
subtitles, no fonts. Only then does it overwrite the old result; if anything is
off, or mkvmerge fails, the old file is not touched. A result that does not exist
yet, or an episode with no external subtitle, is skipped. Works with either
engine and needs only MKVToolNix. The plan shows what will happen
(`REPLACE SUBS` or `SKIP (...)`).

#### Native engine

```toml
[encode]
engine = "native"
profile = "anime480p"
jobs = 2                       # episodes at once; SVT-AV1 at 480p leaves cores idle
aac_encoders = ["qaac", "ffmpeg-fdk", "fdkaac", "ffmpeg-aac"]

[encode.profiles.anime480p]
tag = "BD 480p AV1.Opus"
width = 848                    # 0 keeps the source size
height = 480
encoder = "svt-av1"            # svt-av1 | x265
video = ["--rc", "0", "--crf", "35", "--preset", "4", "--tune", "2",
         "--adaptive-film-grain", "0", "--scd", "1", "--lookahead", "48"]
audio = { codec = "opus", bitrate = 96 }   # opus | aac-lc | he-aac | he-aac-v2 | xhe-aac
color = "bt709"                # bt709 | bt601 | source
crop = "none"                  # none | auto | left,top,right,bottom
# source = "vapoursynth"       # run `script` through vspipe instead of ffmpeg
# script = "scripts/anime.vpy" # macros: %source% %work% %width% %height% %crop_left% ...
```

Per episode: ffmpeg decodes the video, scales it with `zscale` (libzimg, the
library behind VapourSynth's `resize.Spline36`) and pipes 10-bit y4m into
`SvtAv1EncApp` or `x265` with the profile's `video` arguments copied from a
StaxRip command line; concurrently the `--audio-lang` track is encoded —
Opus through `opusenc` (ffmpeg `libopus` when absent), AAC through the first
usable entry of `aac_encoders` (`qaac` needs Apple CoreAudio; `ffmpeg-fdk`
needs an ffmpeg with `libfdk_aac`; `ffmpeg-aac` is AAC-LC only), xHE-AAC
through `exhale` (WAV first, then `exhale <preset> in.wav out.m4a`; preset
from the bitrate). `crop = "auto"` runs ffmpeg `cropdetect` on five frames at
five points of the file before deciding (even values; `none` when nothing
is cropped). With `source = "vapoursynth"` the profile's `script` is copied
to the work folder with its macros expanded and `vspipe --container y4m`
replaces ffmpeg as the y4m producer, so VapourSynth filters (denoise, deband,
custom crops) work exactly as in StaxRip; the script should keep its index
cache in `%work%`. Chapters are
extracted with `mkvextract`, and `mkvmerge` muxes with the source's display
aspect ratio, the audio delay from `minimum_timestamp`, the matching external
subtitles and the chapters. The result is checked with `mkvmerge -J` (size,
one audio track, subtitle count, no fonts, duration within 1 s).

Every tool and the audio encoder are resolved before the first episode starts,
so a profile asking for `he-aac` on a machine without an HE-AAC encoder fails
at plan time with the list of what was tried. Each episode writes
`encode.log` (all command lines and tool output) into its work folder; on
success the log moves to `<work_dir>/logs/<episode>.log` and the intermediates
are deleted, on failure everything stays. An encoder whose output stops
growing for `--stall-min` minutes is killed. `--dry-run` prints the probed
facts and every command line.

### `tui` — profiles, tools and encodes in a terminal UI

```
subx tui [--write-to FILE]
```

A ratatui front end for the parts that are tedious on a command line. Three
tabs (`Tab`/`Shift+Tab` or `1`/`2`/`3`), `q` quits, `Ctrl+C` always quits:

- **Profiles** — every `[encode.profiles.*]` entry, the default marked `*`.
  `Enter` opens the editor: `↑/↓` pick a field, `Enter` types into text fields
  (`Enter` again confirms, `Esc` cancels), `←/→` cycle choices (encoder, audio
  codec, color, source), `s` saves, `S` saves and makes it the default, `Esc`
  closes. `n` starts a new profile, `d` (then `y`) deletes, `*` sets the
  default. Saves go to `--write-to`, else `--config` when given, else the
  existing `subx.local.toml` in the current folder or next to `subx`, else a
  new `subx.local.toml` here — only the profile table changes, comments and
  other keys stay as they were.
- **Encode** — pick profile and engine, type source/output folders, an
  optional `--only` selection and `-j`; `dry run` is on by default so the
  first `r` shows the plan and command lines. `r` runs `subx encode` as a
  child process with its output streaming into the log pane (`PgUp`/`PgDn`
  scroll, `End` follows), `c` cancels.
- **Tools** — the `tools check` table; `i` installs the selected tool
  (`subx tools install <name>` in the log pane), `R` re-probes.

Everything the TUI does is exactly what the CLI does — it only builds the
command lines and edits the TOML — so a profile written here works with
`subx encode --profile <name>` unchanged.

### `tools` — external binaries

```
subx tools check
subx tools install <name>... | all [--no-verify] [--tools-dir DIR]
subx tools where <name>
```

Every command that needs an external program resolves it in this order:
`[tools] dir` → `tools/<name>/` next to `subx` → the `Apps` tree of
`[tools] staxrip_dir` (an existing StaxRip bundle) → `PATH`. A missing tool
stops the command before any work starts, with exit code `3`, the official
download link and the `tools install` line when one applies.

`tools check` prints status, version and location for ffmpeg, ffprobe,
mkvmerge, mkvextract, svt-av1, x265, qaac, opusenc, vspipe and yt-dlp
(qaac is reported *unusable* when Apple CoreAudio is not installed).
`tools install` downloads from the projects' official channels — or, for
SVT-AV1 and x265, the Patman releases StaxRip itself ships — verifies the
publisher's SHA-256 when one exists (otherwise the downloaded hash is printed),
unpacks `.zip`/`.7z` (`.tar.xz` through the system `tar` on Linux), and
re-probes the binary. Nothing is forked, rebuilt or mirrored. VapourSynth is
link-only (it needs Python and plugins; point `[tools] staxrip_dir` at a bundle).

### `self-update` — update subx itself

```
subx self-update [--check] [--to v1.0.0] [--force] [--no-verify]
```

Alias: `subx update`. Looks up the latest GitHub Release of `andrizan/subx`,
downloads the archive for this OS and CPU, checks it against the release's
`SHA256SUMS`, runs the new binary once to confirm it starts and reports the
right version, and only then replaces the running executable. On Windows the
previous binary stays beside it as `subx.exe.old` and is removed by the next
update. The folder holding `subx` must be writable.

- `--check` only reports whether a newer release exists.
- `--to <TAG>` installs that release instead of the latest, older ones too
  (a rollback).
- `--force` reinstalls even when already on that version; `--no-verify` skips
  the checksum.

Prebuilt targets: Windows x64/arm64, Linux x64/arm64, and macOS on Apple Silicon.
macOS is optional: its archive can follow a little after the release, or be missing
when that build failed; `self-update` then says so and changes nothing. A copy installed with `cargo install`
is replaced by the prebuilt one, so `cargo install --list` stops matching it.

## Configuration

Optional `subx.toml` (next to the binary and in the current directory, or one
file via `--config`); CLI flags always win. `subx.local.toml` (gitignored) is
merged over it — keys there win, everything else keeps the `subx.toml` value —
so secrets and machine paths belong there.

| Key | Default | Meaning |
|---|---|---|
| `workers` | `8` | parallel workers for `extract` |
| `lang_priority` | `["id"]` | (reserved) preferred language |
| `default_font` | `"Arial"` | font used by `clean` |
| `libre_url` | `"http://localhost:5000"` | LibreTranslate server |
| `libre_api_key` | — | key for public LibreTranslate instances |
| `translate_engine` | `"libre"` | default `--engine` |
| `ai_base_url` | `"https://api.openai.com/v1"` | OpenAI-compatible endpoint |
| `ai_model` | `"gpt-4o-mini"` | default AI model |
| `ai_api_key` | — | AI key (prefer env, see below) |
| `[tools] dir` | `tools/` next to `subx` | install root and first lookup location for external tools |
| `[tools] staxrip_dir` | — | folder with `StaxRip.exe` (required by `encode`); its `Apps` tree is searched for every tool |
| `[encode] template` | — | StaxRip template name (required by `encode`) |
| `[encode] prefix` / `tag` | `""` | output name prefix and parenthesized tag |
| `[encode] resolution` | `""` | `WIDTHxHEIGHT` locked in StaxRip; empty keeps the template's size |
| `[encode] audio_lang` / `sub_lang` | `"jpn"` / `"id"` | audio track kept, and the one `sync` listens to; subtitle language fallback |
| `[encode] embedded_sub_lang` | `"ind"` | language of the text subtitle inside the video used when the folder has none |
| `[encode] work_dir` | temp | folder for per-episode work copies |
| `[encode] engine` | `"native"` | `native` or `staxrip` |
| `[encode] profile` | — | default `[encode.profiles.*]` entry for the native engine |
| `[encode] jobs` / `stall_min` | `1` / `5` | native: concurrent episodes; minutes without output growth before a kill |
| `[encode] aac_encoders` | `["qaac", "ffmpeg-fdk", "fdkaac", "ffmpeg-aac"]` | AAC encoder preference order |
| `[encode.profiles.<name>]` | — | `tag`, `width`, `height`, `encoder`, `video`, `audio = { codec, bitrate }`, `color`, `crop` |

## Translate engines in depth

Both engines share batching, `⟦n⟧` tag protection, resume cache
(`.subx-translate-cache.json`, hash of engine+model+texts — glossary edits
apply without re-calling), and glossary handling.

### `libre` (default, free)

Needs a server: `docker run -d -p 5000:5000 libretranslate/libretranslate`
(or `--url` + `--api-key` for a public instance). Best for drafts and bulk;
style quality is limited.

### `ai` (release quality, needs key)

One OpenAI-compatible implementation (`POST {base-url}/chat/completions`)
covers every provider — only `--base-url`/`--model` change:

| Provider | `--base-url` | Example `--model` | Key env |
|---|---|---|---|
| OpenAI | `https://api.openai.com/v1` | `gpt-4o-mini` | `OPENAI_API_KEY` |
| OpenRouter | `https://openrouter.ai/api/v1` | `deepseek/deepseek-chat` | `OPENROUTER_API_KEY` |
| DeepSeek | `https://api.deepseek.com/v1` | `deepseek-chat` | `DEEPSEEK_API_KEY` |
| Google Gemini | `https://generativelanguage.googleapis.com/v1beta/openai/` | `gemini-2.0-flash` | `GEMINI_API_KEY` |
| Ollama (local, free) | `http://localhost:11434/v1` | `qwen2.5` | none |
| LM Studio (local) | `http://localhost:1234/v1` | loaded model | none |

Key resolution: `--api-key` → provider env → `SUBX_API_KEY` → `ai_api_key`
(toml). Keys are never logged (masked). `--batch` (default 10 for AI) with
`--context` neighboring lines keeps references consistent; `--glossary`
`ore=aku` is injected into the prompt *and* post-applied; `--dry-run` shows
token estimates first.

## Troubleshooting

| Symptom | Cause / fix |
|---|---|
| `missing external tool(s)` (exit 3) | `subx tools check`, then `subx tools install <name>` or follow the printed link; `[tools] staxrip_dir` reuses a StaxRip bundle |
| `No subtitles found` | file truly has none, or only image subs (copied as `.sup`, not translatable) |
| `LibreTranslate HTTP …` / connection refused | server not running — start docker above or fix `--url` |
| `AI provider rejected the key (401)` | wrong/expired key (masked in the message, never printed) |
| `AI returned N lines, expected M` | model broke numbering — retry, or lower `--batch` |
| `yt-dlp not found` | `winget install yt-dlp` |
| `encode`: `StaxRip folder unknown` / `Not found: ...StaxRip.exe` | set `[tools] staxrip_dir` in `subx.local.toml` or pass `--staxrip-dir` |
| `encode`: `StaxRip is still running` | finish/close StaxRip first, or `--allow-running` |
| `encode`: `Output does not match: resolution=...` | the template's size won; check `--resolution` and the StaxRip log in `Settings\Log Files` |
| `clean` skipped `subs/en/` | add `-r` to recurse into language subfolders |
| `sync`: `confidence … is below --min-confidence` | the subtitle does not match that audio (wrong episode or cut, or music drowns the speech): try another `--audio-track`, a timed subtitle as the second argument, or run `--dry-run --min-confidence 0` to see the guess |
| `self-update`: `cannot write to …` | the folder holding `subx` is not writable; re-run with the permissions to write there |
| mojibake input | files are read as UTF-8; convert legacy encodings first (planned: auto-detect) |
