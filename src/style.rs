use comfy_table::presets::NOTHING;
use comfy_table::{Attribute, Cell, CellAlignment, Color, LineStyle, Table, TableStyle};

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
