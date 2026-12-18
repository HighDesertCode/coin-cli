use anyhow::Result;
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

pub(crate) fn format_time(timestamp: Timestamp, zone: &TimeZone) -> String {
    let local = timestamp.to_zoned_datetime(zone.clone());

    let formatted_local = local.strftime("%Y-%m-%d %H:%M");

    formatted_local.to_string()
}

pub(crate) fn start_of_day(date: Date, zone: &TimeZone) -> Result<Timestamp> {
    let typed_date = date.to_zoned_datetime(zone.clone())?;

    Ok(typed_date.timestamp())
}

#[cfg(test)]
#[path = "unit_tests/style.rs"]
mod tests;
