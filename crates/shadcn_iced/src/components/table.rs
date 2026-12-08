//! A responsive table component.
//!
//! Port of <https://ui.shadcn.com/docs/components/table>.
//!
//! ```no_run
//! # use shadcn_iced::table::table;
//! # fn view<'a>() -> iced::Element<'a, ()> {
//! table(["Invoice", "Status", "Amount"])
//!     .row(["INV001", "Paid", "$250.00"])
//!     .row(["INV002", "Pending", "$150.00"])
//!     .caption("A list of your recent invoices.")
//!     ._boxed()
//! # }
//! ```
use shadcn_iced_core::primitive::pointer;
use shadcn_iced_core::theme::alpha;
use shadcn_iced_core::{Element, font, style, tokens};

use iced::Renderer;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::widget::{Meta, Operation, Tree, Widget, tree};
use iced::advanced::{Renderer as _, Shell, overlay};
use iced::widget::{Column, container, space, text};
use iced::{Background, Color, Event, Length, Rectangle, Size, Theme, Vector, alignment, mouse};

/// A table. See the [module documentation](self).
pub struct Table<'a, Message> {
    headers: Vec<Element<'a, Message>>,
    rows: Vec<(Vec<Element<'a, Message>>, bool)>,
    footer: Option<Vec<Element<'a, Message>>>,
    caption: Option<String>,
    widths: Vec<Length>,
    align: Vec<alignment::Horizontal>,
}

/// Creates a [`Table`] with the given column headers.
///
/// Like an HTML table (`w-full`, `table-layout: auto`), the columns are as
/// wide as their content by default and share the remaining width in
/// proportion to it. See [`Table::widths`].
pub fn table<'a, Message: Clone + 'a, T: Into<Cell<'a, Message>>>(
    headers: impl IntoIterator<Item = T>,
) -> Table<'a, Message> {
    let headers: Vec<Element<'a, Message>> = headers
        .into_iter()
        .map(|header| match header.into() {
            // `font-medium whitespace-nowrap`
            Cell::Text(label) => text(label)
                .size(style::text::SM)
                .line_height(style::text::leading(style::text::SM))
                .font(font::medium())
                .wrapping(text::Wrapping::None)
                ._boxed(),
            Cell::Element(element) => element,
        })
        .collect();

    let columns = headers.len();

    Table {
        headers,
        rows: Vec::new(),
        footer: None,
        caption: None,
        widths: vec![Length::Shrink; columns],
        align: vec![alignment::Horizontal::Left; columns],
    }
}

/// The content of a cell: either text or any element.
pub enum Cell<'a, Message> {
    /// A text cell.
    Text(String),
    /// A custom cell.
    Element(Element<'a, Message>),
}

impl<Message> From<&str> for Cell<'_, Message> {
    fn from(value: &str) -> Self {
        Cell::Text(value.to_owned())
    }
}

impl<Message> From<String> for Cell<'_, Message> {
    fn from(value: String) -> Self {
        Cell::Text(value)
    }
}

impl<'a, Message> From<Element<'a, Message>> for Cell<'a, Message> {
    fn from(value: Element<'a, Message>) -> Self {
        Cell::Element(value)
    }
}

fn cell<'a, Message: 'a>(cell: Cell<'a, Message>) -> Element<'a, Message> {
    match cell {
        // `whitespace-nowrap`
        Cell::Text(value) => text(value)
            .size(style::text::SM)
            .line_height(style::text::leading(style::text::SM))
            .wrapping(text::Wrapping::None)
            ._boxed(),
        Cell::Element(element) => element,
    }
}

impl<'a, Message: Clone + 'a> Table<'a, Message> {
    /// Appends a row.
    pub fn row<T: Into<Cell<'a, Message>>>(self, cells: impl IntoIterator<Item = T>) -> Self {
        self.push_row(cells, false)
    }

    /// Appends a selected row (`data-state=selected`).
    pub fn selected_row<T: Into<Cell<'a, Message>>>(
        self,
        cells: impl IntoIterator<Item = T>,
    ) -> Self {
        self.push_row(cells, true)
    }

    fn push_row<T: Into<Cell<'a, Message>>>(
        mut self,
        cells: impl IntoIterator<Item = T>,
        selected: bool,
    ) -> Self {
        let cells = cells.into_iter().map(|c| cell(c.into())).collect();
        self.rows.push((cells, selected));
        self
    }

    /// Sets the footer row.
    pub fn footer<T: Into<Cell<'a, Message>>>(
        mut self,
        cells: impl IntoIterator<Item = T>,
    ) -> Self {
        self.footer = Some(
            cells
                .into_iter()
                .map(|c| match c.into() {
                    // `font-medium whitespace-nowrap`
                    Cell::Text(value) => text(value)
                        .size(style::text::SM)
                        .font(font::medium())
                        .line_height(style::text::leading(style::text::SM))
                        .wrapping(text::Wrapping::None)
                        ._boxed(),
                    Cell::Element(element) => element,
                })
                .collect(),
        );
        self
    }

    /// Sets the caption displayed below the table.
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Sets the width of the columns:
    ///
    /// - [`Length::Shrink`] (the default) sizes a column to its content, like
    ///   `table-layout: auto`; when the table is wider than its content,
    ///   these columns share the extra width in proportion to their content.
    /// - [`Length::Fixed`] sets the width of a column, padding included
    ///   (e.g. `w-25` is `Length::Fixed(100.0)`).
    /// - [`Length::Fill`] and [`Length::FillPortion`] share the width left by
    ///   the other columns.
    pub fn widths(mut self, widths: impl IntoIterator<Item = Length>) -> Self {
        self.widths = widths.into_iter().collect();
        self
    }

    /// Sets the horizontal alignment of a column.
    pub fn align(mut self, column: usize, align: alignment::Horizontal) -> Self {
        if let Some(slot) = self.align.get_mut(column) {
            *slot = align;
        }
        self
    }
}

/// The kind of a row, which sets its height and its decorations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// `TableHead`: `h-10 px-2`.
    Header,
    /// `TableCell`: `p-2`, `data-[state=selected]:bg-muted`.
    Body { selected: bool },
    /// `TableFooter`: `bg-muted/50`.
    Footer,
}

/// The horizontal padding of the cells (`px-2`).
const PADDING_X: f32 = 8.0;

/// The vertical padding of the body and footer cells (`p-2`).
const PADDING_Y: f32 = 8.0;

/// The height of the header row (`h-10`).
const HEADER_HEIGHT: f32 = 40.0;

/// The width of the borders between rows (`border-b`).
const BORDER: f32 = 1.0;

/// Lays out the cells of a table in a grid, draws the backgrounds and the
/// borders of its rows, and highlights the hovered row (`hover:bg-muted/50`).
struct Grid<'a, Message> {
    /// The cells, row by row; every row has `columns` cells.
    cells: Vec<Element<'a, Message>>,
    rows: Vec<Kind>,
    columns: usize,
    widths: Vec<Length>,
    align: Vec<alignment::Horizontal>,
}

#[derive(Debug, Default)]
struct State {
    /// The vertical position and the height of every row.
    rows: Vec<(f32, f32)>,
    hovered: Option<usize>,
}

impl<Message> Grid<'_, Message> {
    /// Whether a border follows the given row: the header has one
    /// (`[&_tr]:border-b`), the body rows too except the last one
    /// (`[&_tr:last-child]:border-0`), which the footer replaces with its
    /// own (`border-t`).
    fn has_border_after(&self, row: usize) -> bool {
        match self.rows[row] {
            Kind::Header => true,
            Kind::Body { .. } => self.rows.get(row + 1).is_some(),
            Kind::Footer => false,
        }
    }

    /// The widths of the columns, padding included, given the width of
    /// their content and the width of the table.
    fn column_widths(&self, content: &[f32], width: f32) -> Vec<f32> {
        let length = |column: usize| self.widths.get(column).copied().unwrap_or(Length::Shrink);
        let natural: Vec<f32> = content.iter().map(|w| w + 2.0 * PADDING_X).collect();
        let mut widths = vec![0.0; content.len()];
        let mut portions = 0.0;
        let mut auto = 0.0;

        for (column, width) in widths.iter_mut().enumerate() {
            match length(column) {
                Length::Fixed(fixed) => *width = fixed.max(0.0),
                Length::Shrink => {
                    *width = natural[column];
                    auto += natural[column];
                }
                fill => portions += f32::from(fill.fill_factor()),
            }
        }

        let unbounded = !width.is_finite();
        let remaining = if unbounded {
            0.0
        } else {
            (width - widths.iter().sum::<f32>()).max(0.0)
        };

        for (column, width) in widths.iter_mut().enumerate() {
            match length(column) {
                Length::Fixed(_) => {}
                Length::Shrink => {
                    if portions == 0.0 && auto > 0.0 {
                        *width += remaining * natural[column] / auto;
                    }
                }
                // Without a width to fill (in a horizontal scrollable),
                // as wide as their content.
                Length::Fill | Length::FillPortion(_) if unbounded => {
                    *width = natural[column];
                }
                // `FillPortion(0)` columns, alone, share nothing.
                fill if portions > 0.0 => {
                    *width = remaining * f32::from(fill.fill_factor()) / portions;
                }
                _ => {}
            }
        }

        widths
    }
}

impl<Message> Meta for Grid<'_, Message> {}

impl<Message> Widget<Message, Theme, iced::Renderer> for Grid<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn diff(&mut self, tree: &mut Tree) {
        tree.diff_children(&mut self.cells);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &iced::Renderer, limits: &layout::Limits) {
        let columns = self.columns.max(1);

        // The width of the content of every column (`whitespace-nowrap`).
        let unbounded = layout::Limits::new(Size::ZERO, Size::INFINITE);
        let mut content = vec![0.0_f32; columns];

        for (index, (cell, child_tree)) in self.cells.iter_mut().zip(&mut tree.children).enumerate()
        {
            cell.layout(child_tree, renderer, &unbounded);
            let width = child_tree.size.width;

            if width.is_finite() {
                content[index % columns] = content[index % columns].max(width);
            }
        }

        let available = limits.max.width;
        let widths = self.column_widths(&content, available);
        let total: f32 = widths.iter().sum();
        let width = if available.is_finite() {
            available.max(total)
        } else {
            total
        };

        let borders: Vec<bool> = (0..self.rows.len())
            .map(|row| self.has_border_after(row))
            .collect();

        let mut rows = Vec::with_capacity(self.rows.len());
        let mut y = 0.0;
        let mut index = 0;

        for (row, kind) in self.rows.iter().enumerate() {
            let row_first = index;
            let mut content_height = 0.0_f32;

            for width in &widths {
                let (Some(cell), Some(child_tree)) =
                    (self.cells.get_mut(index), tree.children.get_mut(index))
                else {
                    break;
                };
                let inner = (width - 2.0 * PADDING_X).max(0.0);

                cell.layout(
                    child_tree,
                    renderer,
                    &layout::Limits::new(Size::ZERO, Size::new(inner, f32::INFINITY)),
                );
                content_height = content_height.max(child_tree.size.height);
                index += 1;
            }

            let height = match kind {
                Kind::Header => content_height.max(HEADER_HEIGHT),
                Kind::Body { .. } | Kind::Footer => content_height + 2.0 * PADDING_Y,
            };

            let mut x = 0.0;

            for (column, width) in widths.iter().enumerate() {
                let Some(child_tree) = tree.children.get_mut(row_first + column) else {
                    break;
                };
                let inner = (width - 2.0 * PADDING_X).max(0.0);
                let size = child_tree.size;
                let offset = match self
                    .align
                    .get(column)
                    .copied()
                    .unwrap_or(alignment::Horizontal::Left)
                {
                    alignment::Horizontal::Left => 0.0,
                    alignment::Horizontal::Center => (inner - size.width) / 2.0,
                    alignment::Horizontal::Right => inner - size.width,
                };

                // `align-middle`
                child_tree.translation =
                    Vector::new(x + PADDING_X + offset, y + (height - size.height) / 2.0);

                x += widths[column];
            }

            rows.push((y, height));
            y += height;

            if borders[row] {
                y += BORDER;
            }
        }

        tree.state.downcast_mut::<State>().rows = rows;

        tree.size = Size::new(width, y);
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds(), viewport);
        operation.traverse(&mut |operation| {
            for (index, (child_layout, child_tree)) in
                layout.iter_mut(&mut tree.children).enumerate()
            {
                self.cells[index].operate(child_tree, child_layout, viewport, renderer, operation);
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        pointer::observe(event);

        for (index, (child_layout, child_tree)) in layout.iter_mut(&mut tree.children).enumerate() {
            self.cells[index].update(
                child_tree,
                event,
                child_layout,
                cursor,
                renderer,
                shell,
                viewport,
            );
        }

        let bounds = layout.bounds();
        let state = tree.state.downcast_mut::<State>();
        // A tapped row is not hovered once the finger lifted, like
        // `hover:bg-muted/50` on touch screens.
        let hovered = pointer::hover(cursor)
            .position_over(bounds)
            .and_then(|position| {
                state.rows.iter().position(|(y, height)| {
                    let top = bounds.y + y;
                    position.y >= top && position.y < top + height
                })
            });

        if state.hovered != hovered {
            state.hovered = hovered;
            shell.request_redraw();
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let p = tokens(theme).palette;
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<State>();

        let fill = |renderer: &mut iced::Renderer, y: f32, height: f32, color: Color| {
            renderer.fill_quad(
                Quad {
                    bounds: Rectangle {
                        x: bounds.x,
                        y: bounds.y + y,
                        width: bounds.width,
                        height,
                    },
                    ..Quad::default()
                },
                Background::Color(color),
            );
        };

        for (row, (kind, &(y, height))) in self.rows.iter().zip(&state.rows).enumerate() {
            match kind {
                // `data-[state=selected]:bg-muted`
                Kind::Body { selected: true } => fill(renderer, y, height, p.muted),
                // `bg-muted/50`
                Kind::Footer => fill(renderer, y, height, alpha(p.muted, 0.5)),
                Kind::Header | Kind::Body { selected: false } => {}
            }

            // `hover:bg-muted/50`
            if state.hovered == Some(row) && *kind != (Kind::Body { selected: true }) {
                fill(renderer, y, height, alpha(p.muted, 0.5));
            }

            if self.has_border_after(row) {
                fill(renderer, y + height, BORDER, p.border);
            }
        }

        let style = renderer::Style {
            text_color: p.foreground,
        };

        for (index, (child_layout, child_tree)) in layout.iter(&tree.children).enumerate() {
            self.cells[index].draw(
                child_tree,
                renderer,
                theme,
                &style,
                child_layout,
                cursor,
                viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        layout
            .iter(&tree.children)
            .enumerate()
            .map(|(index, (child_layout, child_tree))| {
                self.cells[index].mouse_interaction(
                    child_tree,
                    child_layout,
                    cursor,
                    viewport,
                    renderer,
                )
            })
            .max()
            .unwrap_or_default()
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
        window: Size,
    ) -> Vec<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        overlay::from_children(
            &mut self.cells,
            tree,
            layout,
            renderer,
            viewport,
            translation,
            window,
        )
    }
}

impl<'a, Message: Clone + 'a> From<Table<'a, Message>> for Element<'a, Message> {
    fn from(table: Table<'a, Message>) -> Self {
        let columns = table.headers.len();
        let mut cells: Vec<Element<'a, Message>> = Vec::new();
        let mut rows = Vec::new();

        let mut push = |row: Vec<Element<'a, Message>>, kind: Kind| {
            let count = row.len();
            cells.extend(row.into_iter().take(columns));
            cells.extend((count..columns).map(|_| space()._boxed()));
            rows.push(kind);
        };

        push(table.headers, Kind::Header);

        for (row, selected) in table.rows {
            push(row, Kind::Body { selected });
        }

        if let Some(footer) = table.footer {
            push(footer, Kind::Footer);
        }

        let grid = Grid {
            cells,
            rows,
            columns,
            widths: table.widths,
            align: table.align,
        };

        // `caption-bottom`, `mt-4 text-sm text-muted-foreground`
        let caption = table.caption.map(|caption| {
            container(
                text(caption)
                    .size(style::text::SM)
                    .line_height(style::text::leading(style::text::SM))
                    .style(|theme: &Theme| text::Style {
                        color: Some(tokens(theme).palette.muted_foreground),
                        selection: None,
                    }),
            )
            .padding(iced::Padding::ZERO.top(16))
            .center_x(Length::Fill)
        });

        let mut root_children: Vec<Element<'a, Message>> = vec![grid._boxed()];
        if let Some(caption) = caption {
            root_children.push(caption._boxed());
        }
        Column::with_children(root_children)
            .width(Length::Fill)
            ._boxed()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(widths: Vec<Length>) -> Grid<'static, ()> {
        Grid {
            cells: Vec::new(),
            rows: Vec::new(),
            columns: widths.len(),
            widths,
            align: Vec::new(),
        }
    }

    #[test]
    fn fill_portions_of_zero_are_empty() {
        let widths = grid(vec![Length::FillPortion(0), Length::FillPortion(0)])
            .column_widths(&[10.0, 20.0], 300.0);
        assert_eq!(widths, vec![0.0, 0.0]);

        let widths =
            grid(vec![Length::FillPortion(0), Length::Fill]).column_widths(&[10.0, 20.0], 300.0);
        assert_eq!(widths, vec![0.0, 300.0]);
    }

    #[test]
    fn fixed_widths_are_never_negative() {
        let widths = grid(vec![Length::Fixed(-10.0), Length::Fixed(f32::NAN)])
            .column_widths(&[10.0, 20.0], 300.0);

        assert_eq!(widths, vec![0.0, 0.0]);
    }

    /// Every table of up to 3 columns of these lengths: the widths are
    /// finite, and fill the table when a column takes the width left.
    #[test]
    fn column_widths_are_finite_and_fill_the_table() {
        let lengths = [
            Length::Shrink,
            Length::Fill,
            Length::FillPortion(0),
            Length::FillPortion(3),
            Length::Fixed(40.0),
            Length::Fixed(-5.0),
            Length::Fixed(f32::NAN),
        ];
        let mut tables = vec![vec![]];

        for _ in 0..3 {
            let longer: Vec<Vec<Length>> = tables
                .iter()
                .flat_map(|table: &Vec<Length>| {
                    lengths.iter().map(move |length| {
                        let mut table = table.clone();
                        table.push(*length);
                        table
                    })
                })
                .collect();
            tables.extend(longer);
        }

        for table in tables {
            let content: Vec<f32> = (0..table.len()).map(|i| 10.0 * i as f32).collect();

            for width in [0.0, 50.0, 1000.0, f32::INFINITY] {
                let widths = grid(table.clone()).column_widths(&content, width);
                let total: f32 = widths.iter().sum();

                assert_eq!(widths.len(), table.len());
                assert!(
                    widths.iter().all(|w| w.is_finite() && *w >= 0.0),
                    "{table:?} {widths:?}"
                );

                let natural: f32 = table
                    .iter()
                    .zip(&content)
                    .map(|(length, content)| match length {
                        Length::Fixed(fixed) => fixed.max(0.0),
                        Length::Shrink => content + 2.0 * PADDING_X,
                        _ => 0.0,
                    })
                    .sum();
                assert!(total + 1e-3 >= natural, "{table:?} {widths:?}");

                let shares = table.iter().any(|length| match length {
                    Length::Shrink => true,
                    Length::Fixed(_) => false,
                    fill => fill.fill_factor() > 0,
                });
                if width.is_finite() && natural <= width && shares {
                    assert!((total - width).abs() < 1e-3, "{table:?} {widths:?} {width}");
                }

                // Without a width to fill, every column is as wide as its
                // content (or its fixed width).
                if !width.is_finite() {
                    for ((length, content), width) in table.iter().zip(&content).zip(&widths) {
                        let expected = match length {
                            Length::Fixed(fixed) => fixed.max(0.0),
                            _ => content + 2.0 * PADDING_X,
                        };
                        assert_eq!(*width, expected, "{table:?} {widths:?}");
                    }
                }
            }
        }
    }
}
