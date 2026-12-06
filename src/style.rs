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
mod tests {
    use super::*;

    #[test]
    fn formats_time_as_date_and_minutes() {
        let timestamp: Timestamp = "2026-12-01T15:02:59.526255Z".parse().unwrap();

        assert_eq!(format_time(timestamp, &TimeZone::UTC), "2026-12-01 15:02");
    }

    #[test]
    fn start_of_day_is_midnight_in_the_given_zone() {
        let date: Date = "2026-11-10".parse().unwrap();
        let denver = jiff::tz::offset(-7).to_time_zone();

        let start = start_of_day(date, &denver).unwrap();

        assert_eq!(start.to_string(), "2026-11-10T07:00:00Z");
    }
}
