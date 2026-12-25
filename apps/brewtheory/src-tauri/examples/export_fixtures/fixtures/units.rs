//! The units commands' fixtures.

use brewtheory_lib::boundary::{ErrorDto, QuantityDto};
use brewtheory_lib::units;
use bt_units::NumberFormat;
use serde::Serialize;

use super::{Answer, FixtureFile};

/// A recorded answer, for these arguments in a locale with this decimal separator.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Fixture<Args, T> {
    name: &'static str,
    decimal_separator: &'static str,
    args: Args,
    #[serde(flatten)]
    answer: Answer<T>,
}

/// Runs `command` for each request, given as its name, decimal separator, and arguments.
fn record<Args, T>(
    requests: impl IntoIterator<Item = (&'static str, &'static str, Args)>,
    command: impl Fn(NumberFormat, &Args) -> Result<T, ErrorDto>,
) -> Vec<Fixture<Args, T>> {
    requests
        .into_iter()
        .map(|(name, decimal_separator, args)| {
            let number_format = NumberFormat::from_decimal_separator(decimal_separator);
            Fixture {
                name,
                decimal_separator,
                answer: command(number_format, &args).into(),
                args,
            }
        })
        .collect()
}

pub fn files() -> Vec<FixtureFile> {
    vec![parse_quantity(), convert_quantity(), conversion_info()]
}

fn parse_quantity() -> FixtureFile {
    #[derive(Serialize)]
    struct Args {
        text: &'static str,
        kind: &'static str,
        unit: &'static str,
    }
    let read = |text, kind, unit| Args { text, kind, unit };
    let gravity = |text| read(text, "gravity", "sg");
    let requests = [
        ("point", ".", gravity("1.050")),
        ("comma", ".", gravity("1,050")),
        ("German locale, point", ",", gravity("1.050")),
        ("German locale, comma", ",", gravity("1,050")),
        ("empty", ".", gravity("")),
        ("not a number", ".", gravity("abc")),
        ("out of range", ".", read("-460", "temperature", "F")),
        ("German locale, out of range", ",", gravity("1,350")),
    ];
    let fixtures = record(requests, |number_format, args| {
        units::parse_quantity(number_format, args.text, args.kind, args.unit)
    });
    FixtureFile::new("commands/units/fixtures/parse-quantity.json", &fixtures)
}

fn convert_quantity() -> FixtureFile {
    #[derive(Serialize)]
    struct Args {
        value: QuantityDto,
        kind: &'static str,
        to: &'static str,
    }
    let convert = |value, unit: &str, kind, to| Args {
        value: QuantityDto {
            value,
            unit: unit.to_owned(),
        },
        kind,
        to,
    };
    let to_plato = |sg| convert(sg, "sg", "gravity", "plato");
    let five_gallons = |to| convert(5.0, "gal", "volume_large", to);
    let requests = [
        ("normal", ".", to_plato(1.05)),
        ("warning", ".", to_plato(1.14)),
        ("out of range", ".", to_plato(1.4)),
        ("°P to SG", ".", convert(12.0, "plato", "gravity", "sg")),
        ("exact", ".", five_gallons("l")),
        ("German locale", ",", five_gallons("l")),
        ("German locale, warning", ",", to_plato(1.14)),
        ("unit of another kind", ".", five_gallons("kg")),
    ];
    let fixtures = record(requests, |number_format, args| {
        units::convert_quantity(number_format, &args.value, args.kind, args.to)
    });
    FixtureFile::new("commands/units/fixtures/convert-quantity.json", &fixtures)
}

fn conversion_info() -> FixtureFile {
    #[derive(Serialize)]
    struct Args {
        kind: &'static str,
        from: &'static str,
        to: &'static str,
    }
    let info = |kind, from, to| Args { kind, from, to };
    let requests = [
        ("gravity", ".", info("gravity", "sg", "plato")),
        ("German locale", ",", info("gravity", "sg", "plato")),
        ("no upper bound", ".", info("color", "SRM", "EBC")),
        ("exact", ".", info("volume_large", "l", "gal")),
        ("unit of another kind", ".", info("gravity", "sg", "l")),
    ];
    let fixtures = record(requests, |number_format, args| {
        units::conversion_info(number_format, args.kind, args.from, args.to)
    });
    FixtureFile::new("commands/units/fixtures/conversion-info.json", &fixtures)
}
