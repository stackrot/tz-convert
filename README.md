# tz-convert

Convert times between IANA timezones. This includes UTC, regional names such
as `Africa/Nairobi` and `Pacific/Chatham`, and aliases such as `US/Eastern`.
Timezone data comes from the system database on Linux and from a copy built
into the program on Windows.

Running `tz-convert` without arguments shows local time and UTC. In a terminal,
it then offers searchable source and destination pickers. Type a timezone or
city name to search, press Enter to select, and add as many destinations as you
need. Escape cancels a picker. Invalid dates are explained and can be corrected.

## Download

Download and extract an archive from the [latest release](https://github.com/stackrot/tz-convert/releases/latest):

| Platform | Download | Requirements |
| --- | --- | --- |
| Linux | [tz-convert-linux.zip](https://github.com/stackrot/tz-convert/releases/latest/download/tz-convert-linux.zip) | x86-64, tzdata |
| Windows | [tz-convert-windows.zip](https://github.com/stackrot/tz-convert/releases/latest/download/tz-convert-windows.zip) | x86-64 |

On Linux:

```sh
unzip tz-convert-linux.zip
chmod +x tz-convert
./tz-convert
```

On Windows, extract the ZIP and run `tz-convert.exe`. From PowerShell:

```powershell
Expand-Archive tz-convert-windows.zip
.\tz-convert-windows\tz-convert.exe
```

Each new release includes `SHA256SUMS` for verifying the downloaded archives.

## Command-line usage

List every supported timezone:

```sh
tz-convert --list-timezones
```

Convert a London time to New York and Kathmandu:

```sh
tz-convert --time "2026-07-15 12:00" --from Europe/London --to America/New_York,Asia/Kathmandu
```

`--to` can also be repeated. The source timezone is always displayed alongside
the destinations, and duplicate destinations appear only once.

Show the current time in selected zones, or in every zone:

```sh
tz-convert --to Africa/Nairobi --to Pacific/Chatham
tz-convert --all
```

Convert a time to every zone:

```sh
tz-convert --time "2026-12-31 23:30" --from UTC --all
```

`--from` defaults to `local`, which uses the system timezone, or `TZ` if it is
set. An invalid `TZ` is an error. `local` can also be used as a destination.
Timezone names are not case-sensitive. Output uses the spelling shown by
`--list-timezones`. With no destinations, the output shows the source timezone
and UTC. Omit `--time` to use the current instant.

Explicit command-line options never prompt. With no arguments and redirected
input or output, the program prints local time and UTC and exits. Invalid input
returns a non-zero exit status. Use `--help` for all options.

## Dates and daylight saving

Enter dates as `YYYY-MM-DD HH:MM` in the source timezone. Output includes the
date, timezone abbreviation and numeric UTC offset, including fractional-hour
and historical second-level offsets.

Times skipped by a clock change are rejected. Times that occur twice when
clocks go back are also rejected, with both possible offsets shown. To convert
one of those occurrences, supply its unambiguous UTC time with `--from UTC`.

Years from 0000 to 9999 are accepted, always as four digits. Dates far in the
future use each zone's current daylight saving rules. Dates before a zone
adopted standard time use its local mean time from the timezone database.

On Linux, conversions use the rules in the system timezone database, which the
distribution's `tzdata` package keeps up to date. Windows builds use the copy
included at build time, so rule changes there need an updated build.

## Build and checks

Install stable Rust, then:

```sh
cargo build --release --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
```

The binary is `target/release/tz-convert` on Linux and
`target/release/tz-convert.exe` on Windows. `Cargo.lock` records the dependency
versions used by builds.

CI checks formatting, Clippy and tests on Linux and Windows, and checks the
lockfile against RustSec advisories. Pushes to `main` that change `src/`,
`Cargo.toml` or `Cargo.lock` publish both archives and their checksums once
those checks pass.

Report bugs on the [Issues page](https://github.com/stackrot/tz-convert/issues).
