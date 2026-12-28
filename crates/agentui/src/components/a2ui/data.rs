//! The closed, read-only data catalog. Layout and paint come from the theme.
use super::{list, notice, string, ui};
use crate::{chart::ChartSeries, shell::rail_fit::name_width, theme::number};
use nsh_base::plot::{AxisPlacement, BandScale, Scale, TickFormat};
use nsh_core::{
    element::{RowAccessor, Rows},
    geometry::Percentage,
    prelude::*,
};
use serde_json::Value;

pub(super) const CATALOG: &str = "urn:agentui:data:1";
pub(super) const BASIC: &str = "https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json";

fn keys(v: &Value, expected: &[&str]) -> Result<(), String> {
    let obj = v.as_object().ok_or("expected object")?;
    if obj.len() != expected.len() || !expected.iter().all(|k| obj.contains_key(*k)) {
        return Err(format!("expected fields {}", expected.join(", ")));
    }
    Ok(())
}

fn array(v: &Value) -> Result<&[Value], String> {
    v.as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| "expected array".into())
}

// Validate before stripping any unsupported Basic directives.
pub(super) fn validate(body: &Value) -> Result<(), String> {
    keys(body, &["surfaceId", "catalogId", "components"])?;
    let [c] = list(&body["components"]) else {
        return Err("expected one data component".into());
    };
    if c["id"] != "root" {
        return Err("expected root".into());
    }
    let mut chars = 0;
    let mut label = |v: &Value, empty: bool| -> Result<(), String> {
        let s = v.as_str().ok_or("expected text")?;
        let n = s.chars().count();
        chars += n;
        if n > 96
            || chars > 4096
            || (!empty && s.trim().is_empty())
            || s.chars()
                .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
        {
            return Err("invalid text (96 characters each, 4096 total)".into());
        }
        Ok(())
    };
    let number = |v: &Value| v.is_null() || v.as_f64().is_some_and(f64::is_finite);
    label(&c["title"], false)?;
    match string(&c["component"]) {
        "Table" => {
            keys(c, &["id", "component", "title", "columns", "rows"])?;
            let columns = array(&c["columns"])?;
            let rows = array(&c["rows"])?;
            if !(1..=6).contains(&columns.len()) || rows.len() > 40 {
                return Err("expected 1–6 columns and up to 40 rows".into());
            }
            for name in columns {
                label(name, false)?
            }
            for row in rows {
                let row = array(row)?;
                if row.len() != columns.len() {
                    return Err("row length must match columns".into());
                }
                for v in row {
                    if !number(v) {
                        label(v, true)?
                    }
                }
            }
        }
        "Chart" => {
            keys(c, &["id", "component", "title", "kind", "labels", "series"])?;
            if !matches!(string(&c["kind"]), "bar" | "line") {
                return Err("expected line or bar".into());
            }
            let labels = array(&c["labels"])?;
            let series = array(&c["series"])?;
            if labels.len() > 64 || series.len() > 3 || series.is_empty() && !labels.is_empty() {
                return Err("expected up to 64 points and 1–3 series".into());
            }
            for l in labels {
                label(l, false)?
            }
            for item in series {
                keys(item, &["name", "values"])?;
                label(&item["name"], false)?;
                let values = array(&item["values"])?;
                if labels.len() != values.len() || !values.iter().all(number) {
                    return Err("expected a finite number or null per label".into());
                }
            }
        }
        _ => return Err("expected Table or Chart".into()),
    }
    Ok(())
}

fn value(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => "—".into(),
        _ => v.to_string(),
    }
}

fn grid(title: String, cols: Vec<String>, rows: Vec<Vec<String>>) -> AnyElement {
    // Rows are independent flex containers. Give each column the same basis
    // in every row and leave overflow to Table's horizontal scroll view.
    let size = number::text_sm();
    let widths = cols
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let header = name_width(name, size + 0.5);
            let widest = rows
                .iter()
                .map(|r| name_width(&r[i], size))
                .fold(header, f32::max);
            (widest.ceil() + 19.).max(46.)
        })
        .collect::<Vec<_>>();
    let total = px(widths.iter().sum::<f32>());
    let mut body = ui::table_body().min_w(total);
    let missing = rows.iter().flatten().any(|v| v == "—");
    for row in rows {
        let mut cells = ui::table_row();
        for (val, w) in row.into_iter().zip(&widths) {
            cells = cells.child(
                ui::table_cell()
                    .w(px(*w))
                    .flex_shrink_0()
                    .flex_grow(1.0)
                    .child(val),
            )
        }
        body = body.child(cells);
    }
    let mut head = ui::table_row();
    for (name, w) in cols.into_iter().zip(widths) {
        head = head.child(
            ui::table_head()
                .w(px(w))
                .flex_shrink_0()
                .flex_grow(1.0)
                .child(name),
        )
    }
    let mut layout = view().min_w_0().w_full().gap_1().child(
        ui::table()
            .accessibility_label(title)
            .child(ui::table_header().min_w(total).child(head))
            .child(body),
    );
    if missing {
        layout = layout.child(notice("—  Missing value"));
    }
    layout.into_element()
}

fn tick(v: f64) -> String {
    if v == 0.0 {
        "0".into()
    } else if v.abs() >= 10000. || v.abs() < 0.01 {
        format!("{v:.1e}")
    } else {
        format!("{v:.2}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned()
    }
}

fn indexed_label(label: &Value, count: usize) -> bool {
    count > 7 || name_width(string(label), number::text_xs()) > 32.
}

fn panel(c: &Value, i: usize, item: &Value, scale: f64, range: [f64; 2]) -> AnyElement {
    let bar = c["kind"] == "bar";
    let raw = list(&item["values"]);
    let labels = list(&c["labels"]);
    let name = string(&item["name"]);
    let count = raw.len();
    let token = ["chart-1", "chart-2", "chart-3"][i];
    let heading = format!("{}   {name}", i + 1);
    let readout = labels
        .iter()
        .zip(raw)
        .map(|(l, v)| format!("{} {}", string(l), value(v)))
        .collect::<Vec<_>>()
        .join(", ");
    let legend = view()
        .flex_row()
        .gap_2()
        .items_center()
        .child(
            view()
                .w_3()
                .flex_shrink_0()
                .h_3()
                .rounded_sm()
                .style_with(move |s| s.bg(crate::theme::color_token(token))),
        )
        .child(
            ui::text()
                .flex_1()
                .min_w_0()
                .size(ui::TextSize::Sm)
                .weight(ui::TextWeight::Medium)
                .child(heading),
        );
    let lane = view().gap_1().min_w_0().child(legend);
    if raw.iter().all(Value::is_null) {
        return lane.child(notice("No data")).into_element();
    }
    let ys = plot_values(raw, scale);
    let ticks = axis_ticks(range);
    // Axis labels are painted outside the plot rectangle.
    let gutter = ticks
        .iter()
        .map(|v| name_width(&tick(*v * scale), number::text_xs()))
        .fold(0.0, f32::max)
        .ceil()
        + 12.;
    let x_scale = if bar {
        let mut band = BandScale::default();
        band.padding_inner = Percentage(0.32);
        band.padding_outer = Percentage(0.16);
        band.max_band_width = Some(px(58.));
        Scale::Band(band)
    } else {
        Scale::Linear {
            domain: Some([-0.2, (count - 1) as f64 + 0.2]),
            reverse: false,
        }
    };
    let rows = Rows::from_columns(count, [(SharedString::from("v"), ys.clone())]);
    let pad = (range[1] - range[0]) * 0.08;
    let mut plot = ui::chart_plot()
        .w_full()
        .h_full()
        .data(rows)
        .x_scale(x_scale)
        .y_scale(Scale::Linear {
            domain: Some([range[0] - pad, range[1] + pad]),
            reverse: false,
        })
        .accessibility_label(format!("{} chart, {name}. {readout}", string(&c["kind"])))
        .interactive(false)
        .child(ui::chart_grid().y(ticks.clone()))
        .child(
            ui::chart_axis()
                .placement(AxisPlacement::Left)
                .tick_values(ticks)
                .format(TickFormat::from_fn(move |v, _| tick(v * scale).into())),
        );
    if bar {
        plot = plot.child(ui::chart_bar().data_key("v"));
    } else {
        // The plot joins all finite points. Split into consecutive runs so that
        // a missing value leaves a real gap. Dots keep lone samples visible.
        let mut at = 0;
        while at < count {
            if raw[at].is_null() {
                at += 1;
                continue;
            }
            let from = at;
            while at < count && !raw[at].is_null() {
                at += 1
            }
            let run = Rows::from_columns(
                at - from,
                [
                    (SharedString::from("v"), ys[from..at].to_vec()),
                    (
                        SharedString::from("x"),
                        (from..at).map(|k| k as f64).collect::<Vec<_>>(),
                    ),
                ],
            );
            plot = plot.child(
                ui::chart_line()
                    .data_key("v")
                    .data(run)
                    .x(RowAccessor::from("x"))
                    .dot(count <= 20 || at == from + 1)
                    .dot_class(format!("size-1.5 rounded-full bg-{token}")),
            );
        }
    }
    let xlabels = labels
        .iter()
        .enumerate()
        .map(|(j, l)| {
            if indexed_label(l, count) {
                format!("#{}", j + 1)
            } else {
                value(l)
            }
        })
        .collect::<Vec<_>>();
    let xticks = if count > 6 {
        vec![0., ((count - 1) / 2) as f64, (count - 1) as f64]
    } else {
        (0..count).map(|j| j as f64).collect()
    };
    plot = plot.child(
        ui::chart_axis()
            .placement(AxisPlacement::Bottom)
            .tick_values(xticks)
            .format(TickFormat::from_fn(move |v, _| {
                xlabels
                    .get(v.round() as usize)
                    .cloned()
                    .unwrap_or_default()
                    .into()
            })),
    );
    lane.child(
        view()
            .w_full()
            .min_w_0()
            .pl(px(gutter))
            .pr_2()
            .pb_6()
            .child(
                ui::chart_container()
                    .config(vec![ChartSeries::new("v", name.to_owned(), token)])
                    .w_full()
                    .h(px(110.))
                    .flex_col()
                    .child(plot),
            ),
    )
    .into_element()
}

pub(super) fn render(c: &Value) -> AnyElement {
    let title = value(&c["title"]);
    let mut layout = view().gap_3().w_full().min_w_0().child(
        ui::text()
            .weight(ui::TextWeight::Semibold)
            .child(title.clone()),
    );
    if c["component"] == "Table" {
        let cols = list(&c["columns"]).iter().map(value).collect();
        let rows = list(&c["rows"])
            .iter()
            .map(|row| list(row).iter().map(value).collect())
            .collect::<Vec<_>>();
        let empty = rows.is_empty();
        layout = layout.child(grid(title, cols, rows));
        if empty {
            layout = layout.child(notice("No data"))
        }
        return layout.into_element();
    }
    let labels = list(&c["labels"]);
    if labels.is_empty() {
        return layout.child(notice("No data")).into_element();
    }
    let series = list(&c["series"]);
    let (low, high) = series
        .iter()
        .flat_map(|s| list(&s["values"]))
        .filter_map(Value::as_f64)
        .fold((0.0_f64, 0.0_f64), |(low, high), n| {
            (low.min(n), high.max(n))
        });
    let scale = high.max(-low);
    let (scale, range) = if scale == 0.0 {
        (1.0, [0., 1.])
    } else {
        (scale, [low / scale, high / scale])
    };
    let mut cols = vec!["Label".to_owned()];
    for (i, item) in series.iter().enumerate() {
        cols.push(format!("{}  {}", i + 1, string(&item["name"])));
        layout = layout.child(panel(c, i, item, scale, range));
    }
    let rows = labels
        .iter()
        .enumerate()
        .map(|(j, l)| {
            let name = if indexed_label(l, labels.len()) {
                format!("#{}  {}", j + 1, string(l))
            } else {
                value(l)
            };
            let mut cells = vec![name];
            cells.extend(series.iter().map(|s| value(&s["values"][j])));
            cells
        })
        .collect();
    layout.child(grid(title, cols, rows)).into_element()
}

fn plot_values(raw: &[Value], scale: f64) -> Vec<f64> {
    raw.iter()
        // The plot skips non-finite positions. Preserve the category slot
        // without drawing a bar for a missing sample.
        .map(|v| v.as_f64().map_or(f64::NAN, |n| n / scale))
        .collect()
}
fn axis_ticks(range: [f64; 2]) -> Vec<f64> {
    let mut ticks = vec![0.];
    if range[0] < 0.0 {
        ticks.insert(0, range[0])
    }
    if range[1] > 0.0 {
        ticks.push(range[1])
    }
    if ticks.len() == 2 {
        ticks.insert(1, (ticks[0] + ticks[1]) * 0.5)
    }
    // Reserve room around the baseline for two adjacent label boxes.
    let space = (range[1] - range[0]) * 0.2;
    ticks.retain(|v| *v == 0. || v.abs() >= space);
    ticks
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a2ui_missing_bar_is_a_gap() {
        let ys = plot_values(&[Value::from(0), Value::Null], 1.);
        assert_eq!(ys[0], 0.);
        assert!(ys[1].is_nan());
    }
    #[test]
    fn a2ui_axis_label_spacing() {
        for r in [[-0.001, 1.], [-1., 0.001], [-1., 1.], [0., 1.]] {
            let ts = axis_ticks(r);
            assert!(ts.contains(&0.));
            assert!(ts.windows(2).all(|w| w[1] - w[0] >= (r[1] - r[0]) * 0.2));
        }
    }
}
