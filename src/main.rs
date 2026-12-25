use clap::Parser;
use colored::Colorize;
use dialoguer::console::Term;
use dialoguer::{Confirm, FuzzySelect, Input, theme::ColorfulTheme};
use jiff::{Timestamp, civil::DateTime, tz::TimeZone};
use std::error::Error;
use std::io::{self, IsTerminal, Write};
use std::process::{self, ExitCode};
use std::sync::Once;

mod table;
mod time;
mod zone;

use zone::Zone;

#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Time to convert, in YYYY-MM-DD HH:MM format
    #[arg(long, value_parser = time::parse)]
    time: Option<DateTime>,

    /// Source IANA timezone, or 'local' for the system timezone
    #[arg(long, default_value = "local", value_name = "ZONE")]
    from: Zone,

    /// Destination timezone; repeat or separate names with commas
    #[arg(
        long,
        value_delimiter = ',',
        value_name = "ZONE",
        conflicts_with = "all"
    )]
    to: Vec<Zone>,

    /// Display the time in every available IANA timezone
    #[arg(long)]
    all: bool,

    /// List every available IANA timezone name and exit
    #[arg(long, conflicts_with_all = ["time", "from", "to", "all"])]
    list_timezones: bool,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error)
            if error
                .downcast_ref::<io::Error>()
                .is_some_and(|error| error.kind() == io::ErrorKind::BrokenPipe) =>
        {
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();

    if args.list_timezones {
        let mut output = io::stdout().lock();
        for zone in zone::all() {
            writeln!(output, "{zone}")?;
        }
        return Ok(());
    }

    for zone in std::iter::once(&args.from).chain(&args.to) {
        zone.check()?;
    }

    let time = match args.time {
        Some(time) => args.from.resolve(time)?,
        None => Timestamp::now(),
    };
    let destinations = if args.all {
        zone::all()
    } else if args.to.is_empty() {
        vec![Zone::Named(TimeZone::UTC)]
    } else {
        args.to
    };

    display(time, &args.from, &destinations, args.time.is_some())?;

    if std::env::args_os().len() == 1
        && io::stdin().is_terminal()
        && io::stdout().is_terminal()
        && io::stderr().is_terminal()
    {
        ctrlc::set_handler(|| cancel())?;
        interactive().inspect_err(|error| {
            if interrupted(error.as_ref()) {
                cancel();
            }
            let _ = Term::stderr().show_cursor();
        })?;
    }

    Ok(())
}

/// dialoguer hides the cursor while it waits and doesn't restore it on Ctrl-C.
/// The signal handler and the interrupted prompt can both get here, on
/// different threads, so only the first one writes.
fn cancel() -> ! {
    static CANCELLED: Once = Once::new();
    CANCELLED.call_once(|| {
        let term = Term::stderr();
        let _ = term.show_cursor();
        let _ = term.write_line("");
        process::exit(130);
    });
    unreachable!("the first caller exits the process");
}

fn interrupted(error: &(dyn Error + 'static)) -> bool {
    matches!(
        error.downcast_ref(),
        Some(dialoguer::Error::IO(error)) if error.kind() == io::ErrorKind::Interrupted
    )
}

fn display(
    time: Timestamp,
    source: &Zone,
    destinations: &[Zone],
    converted: bool,
) -> io::Result<()> {
    let heading = if converted {
        "Converted times"
    } else {
        "Current times"
    };
    let mut output = io::stdout().lock();
    writeln!(output, "{} (source: {source}):", heading.bold().cyan())?;

    let mut rows = vec![["Timezone", "Time", "UTC offset"].map(String::from)];
    let mut displayed = Vec::new();

    for zone in std::iter::once(source).chain(destinations) {
        if displayed.contains(&zone) {
            continue;
        }
        displayed.push(zone);
        rows.push([
            zone.to_string(),
            zone.format(time, "%Y-%m-%d %H:%M:%S %Z"),
            zone.format(time, "%::z"),
        ]);
    }

    table::write(&mut output, &rows)
}

fn select_zone(prompt: &str, default: Zone) -> Result<Option<Zone>, dialoguer::Error> {
    let mut zones = vec![Zone::Local];
    zones.extend(zone::all());
    let selected = FuzzySelect::with_theme(&ColorfulTheme::default())
        .with_prompt(prompt)
        .items(&zones)
        .default(zones.iter().position(|zone| *zone == default).unwrap_or(0))
        .max_length(12)
        .interact_opt()?;
    Ok(selected.map(|index| zones.swap_remove(index)))
}

fn interactive() -> Result<(), Box<dyn Error>> {
    if Confirm::new()
        .with_prompt("Convert a time?")
        .default(false)
        .interact_opt()?
        != Some(true)
    {
        return Ok(());
    }

    let Some(source) = select_zone("Source timezone (type to search)", Zone::Local)? else {
        return Ok(());
    };
    let input: String = Input::new()
        .with_prompt(format!("Time in {source} (YYYY-MM-DD HH:MM)"))
        .default(source.format(Timestamp::now(), "%Y-%m-%d %H:%M"))
        .validate_with(|value: &String| {
            time::parse(value)
                .and_then(|time| source.resolve(time))
                .map(|_| ())
        })
        .interact_text()?;
    let time = source.resolve(time::parse(&input)?)?;
    let destinations = select_destinations()?;

    if !destinations.is_empty() {
        display(time, &source, &destinations, true)?;
    }
    Ok(())
}

fn select_destinations() -> Result<Vec<Zone>, dialoguer::Error> {
    let mut destinations = Vec::new();

    while let Some(zone) = select_zone(
        "Destination timezone (type to search)",
        Zone::Named(TimeZone::UTC),
    )? {
        if !destinations.contains(&zone) {
            destinations.push(zone);
        }
        if Confirm::new()
            .with_prompt("Add another destination?")
            .default(false)
            .interact_opt()?
            != Some(true)
        {
            break;
        }
    }

    Ok(destinations)
}
