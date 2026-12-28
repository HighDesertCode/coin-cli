use anyhow::{Context, Result};
use comfy_table::presets::NOTHING;
use comfy_table::{Attribute, Cell, CellAlignment, Color, LineStyle, Table, TableStyle};
use jiff::civil::Date;
use jiff::{Timestamp, tz::TimeZone};

pub(crate) const TABLE_STYLE: TableStyle = NOTHING.header_separator(LineStyle::none().fill('─'));
pub(crate) const MAIN_COLOR: Color = Color::Rgb {
    r: 222,
    g: 165,
    b: 132,
};

pub(crate) fn table_headers(titles: &[&str]) -> Vec<Cell> {
    let mut cells = Vec::new();

    for title in titles {
        let bold = Cell::new(title).add_attribute(Attribute::Bold);

        cells.push(bold);
    }

    cells
}

pub(crate) fn align_right(table: &mut Table, columns: &[usize]) {
    for index in columns {
        if let Some(column) = table.column_mut(*index) {
            column.set_cell_alignment(CellAlignment::Right);
        }
    }
}

pub(crate) fn format_date(timestamp: Timestamp, zone: &TimeZone) -> String {
    let local = timestamp.to_zoned_datetime(zone.clone());

    let formatted_local = local.strftime("%Y-%m-%d");

    formatted_local.to_string()
}

pub(crate) fn start_of_day(date: Date, zone: &TimeZone) -> Result<Timestamp> {
    let typed_date = date.to_zoned_datetime(zone.clone())?;

    Ok(typed_date.timestamp())
}

pub(crate) fn format_price(raw: &str) -> Result<String> {
    let price: f64 = raw
        .parse()
        .with_context(|| format!("invalid price: {raw}"))?;

    if price >= 1.0 {
        format_dollars(raw)
    } else {
        Ok(format!("${price:.6}"))
    }
}

pub(crate) fn format_dollars(raw: &str) -> Result<String> {
    let amount: f64 = raw
        .parse()
        .with_context(|| format!("invalid dollar amount: {raw}"))?;

    let amount = format!("{amount:.2}");

    let (dollars, cents) = amount
        .split_once('.')
        .context("failed to split amount at delimiter")?;

    let (sign, dollars) = match dollars.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", dollars),
    };
    Ok(format!("{sign}${}.{}", add_separators(dollars), cents))
}

fn add_separators(digits: &str) -> String {
    let mut amount = String::new();

    let length = digits.len();

    for (index, digit) in digits.chars().enumerate() {
        let leftover = length - index;

        if leftover % 3 == 0 && index != 0 {
            amount.push(',');
        }

        amount.push(digit);
    }

    amount
}

#[cfg(test)]
#[path = "unit_tests/style.rs"]
mod tests;
