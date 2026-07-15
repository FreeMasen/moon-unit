//! Example binary: render the Moon's phase and position on the horizon using ratatui.
//!
//! Reads observer coordinates from `MOON_UNIT_LAT` and `MOON_UNIT_LONG` environment
//! variables, defaulting to Minneapolis, MN (44.9778° N, 93.2650° W) if unset.
//!
//! Usage:
//!   cargo run --example moon_horizon
//!   MOON_UNIT_LAT=35.6895 MOON_UNIT_LONG=139.6917 cargo run --example moon_horizon

use std::env;
use std::io::{self, stdout};
use std::time::Duration;

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Padding, Paragraph},
    Terminal,
};
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Alignment, Direction};

use lunar_position::{
    julian, lunar_phase, moon_position, ObserverPosition,
};

/// Default observer location: Minneapolis, MN.
const DEFAULT_LAT: f64 = 44.9778;
const DEFAULT_LON: f64 = -93.2650;

/// Read observer coordinates from env vars or fall back to Minneapolis.
fn observer_from_env() -> ObserverPosition {
    let lat = env::var("MOON_UNIT_LAT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_LAT);
    let lon = env::var("MOON_UNIT_LONG")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_LON);
    ObserverPosition::from_degrees(lat, lon, 0.0)
}

/// Current UTC time components.
fn now_utc() -> (i32, u32, u32, u32, u32, u32) {
    // Use std::time for a rough epoch, then convert to date/time.
    // We'll use a simple approach: get seconds since UNIX epoch and convert.
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    timestamp_to_utc(secs)
}

/// Convert a UNIX timestamp (seconds since 1970-01-01 00:00 UTC) to UTC date components.
///
/// Uses Howard Hinnant's `civil_from_days` algorithm
/// (https://howardhinnant.github.io/date_algorithms.html).
fn timestamp_to_utc(secs: u64) -> (i32, u32, u32, u32, u32, u32) {
    let days_since_epoch = (secs / 86_400) as i64;
    let secs_of_day = secs % 86_400;

    let hour = (secs_of_day / 3600) as u32;
    let minute = ((secs_of_day % 3600) / 60) as u32;
    let second = (secs_of_day % 60) as u32;

    // Convert days since 1970-01-01 to (year, month, day).
    // 719468 = days from 0000-03-01 to 1970-01-01 (Hinnant's epoch offset).
    let z = days_since_epoch + 719_468;

    let era = if z >= 0 { z / 146_097 } else { (z - 146_096) / 146_097 };
    let doe = z - era * 146_097;                        // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365; // [0, 399]
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);   // [0, 365]
    let mp = (5 * doy + 2) / 153;                       // [0, 11]
    let d = doy - (153 * mp + 2) / 5 + 1;               // [1, 31]
    let m = if mp < 10 { mp + 3 } else { mp - 9 };        // [1, 12]
    let year = if m <= 2 { y + 1 } else { y };

    (year as i32, m as u32, d as u32, hour, minute, second)
}

/// Convert radians to degrees.
fn to_deg(rad: f64) -> f64 {
    rad * 180.0 / std::f64::consts::PI
}

/// Normalize an angle in degrees to [0, 360).
fn normalize_deg(deg: f64) -> f64 {
    let d = deg % 360.0;
    if d < 0.0 { d + 360.0 } else { d }
}
/// Draw a panorama horizon view facing toward the Moon's azimuth.
///
/// The observer stands and looks in the direction of the Moon. The
/// semicircle shows 180° of sky centered on that heading:
///
/// - The flat horizon line is at the bottom.
/// - The arc spans ±90° from the facing direction.
/// - The Moon is at center, raised by its elevation.
/// - Cardinal directions (N/E/S/W) are placed where they fall along the arc.
#[allow(clippy::needless_range_loop)]
fn draw_horizon(f: &mut ratatui::Frame<'_>, area: Rect, az_deg: f64, el_deg: f64, above_horizon: bool) {
    let facing = format!("Facing {:.0}° (toward Moon)", az_deg);
    let block = Block::default()
        .borders(Borders::ALL)
        .title(format!("Horizon — {facing}"))
        .title_alignment(Alignment::Center);

    let inner = block.inner(area);
    f.render_widget(block, area);

    if !above_horizon {
        let msg = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "  ☾  Moon is below the horizon",
                Style::default().fg(Color::DarkGray).add_modifier(Modifier::DIM),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "  The Moon will appear here when it rises.",
                Style::default().fg(Color::DarkGray),
            )),
        ])
        .alignment(Alignment::Center);
        f.render_widget(msg, inner);
        return;
    }

    let width = inner.width as usize;
    let height = inner.height as usize;
    let center_x = width as f64 / 2.0;
    let horizon_y = (height - 1) as f64; // Horizon line at the bottom row.
    let arc_radius = (width as f64 / 2.0).min(height as f64 * 2.0) * 0.9;

    // Build the scene as a grid of chars.
    let mut grid: Vec<Vec<char>> = vec![vec![' '; width]; height];

    // Draw the horizon line across the full width.
    for x in 0..width {
        grid[horizon_y as usize][x] = '─';
    }

    // Draw the semicircle arc above the horizon.
    for x in 0..width {
        let dx = x as f64 - center_x;
        if dx.abs() <= arc_radius {
            let dy = (arc_radius * arc_radius - dx * dx).sqrt();
            let y = horizon_y - dy;
            if y >= 0.0 && (y as usize) < height {
                grid[y as usize][x] = '─';
            }
        }
    }

    // Place cardinal direction labels along the horizon line.
    // The observer faces `az_deg`. A direction at azimuth `card_az` appears
    // at relative angle `rel = card_az - facing`, normalized to [-180, 180].
    // If |rel| <= 90°, the label is visible and placed at:
    //   x = center_x + (rel / 90) * (width / 2 - margin)
    let cardinals: [(char, f64); 4] = [
        ('N', 0.0),
        ('E', 90.0),
        ('S', 180.0),
        ('W', 270.0),
    ];
    let half_width = (width as f64 / 2.0).min(arc_radius) - 1.0;
    for (ch, card_az) in cardinals {
        let mut rel = card_az - az_deg;
        // Normalize to [-180, 180).
        while rel < -180.0 { rel += 360.0; }
        while rel > 180.0 { rel -= 360.0; }
        if rel.abs() <= 90.0 {
            let x = center_x + (rel / 90.0) * half_width;
            let xi = x.round() as i64;
            if xi >= 0 && (xi as usize) < width {
                grid[horizon_y as usize][xi as usize] = ch;
            }
        }
    }

    // Place the Moon at center (we're facing it), raised by its elevation.
    // The Moon's x is always center_x (relative azimuth = 0).
    // The Moon's y rises from the horizon by (el/90) * arc_height.
    let el_frac = (el_deg / 90.0).clamp(0.0, 1.0);
    let moon_y = horizon_y - el_frac * arc_radius;
    let moon_x = center_x;

    let mx = moon_x.round() as i64;
    let my = moon_y.round() as i64;

    if mx >= 0 && (mx as usize) < width && my >= 0 && (my as usize) < height {
        let mxu = mx as usize;
        let myu = my as usize;
        // Draw moon glyph with glow.
        if mxu > 0 && (mxu + 1) < width {
            grid[myu][mxu - 1] = '°';
        }
        grid[myu][mxu] = 'O';
        if mxu + 1 < width {
            grid[myu][mxu + 1] = '°';
        }
        // Draw a vertical trace from the moon down to the horizon to show elevation.
        for y in (myu + 1)..(horizon_y as usize) {
            if grid[y][mxu] == ' ' {
                grid[y][mxu] = '·';
            }
        }
    }

    // Render the grid as a Paragraph.
    let lines: Vec<Line> = grid
        .iter()
        .map(|row| Line::from(row.iter().collect::<String>()))
        .collect();

    let para = Paragraph::new(lines);
    f.render_widget(para, inner);
}

/// Draw the Moon phase visualization using a text-based representation.
fn draw_phase(f: &mut ratatui::Frame<'_>, area: Rect, phase: &lunar_position::LunarPhase) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title("Moon Phase")
        .title_alignment(Alignment::Center);

    let inner = block.inner(area);
    f.render_widget(block, area);

    let k = phase.illuminated_fraction;
    let waxing = phase.elongation < std::f64::consts::PI;

    // Build a text representation of the moon phase using ASCII art.
    // The moon is a circle where the right side is illuminated if waxing,
    // left side if waning.
    let lines = build_moon_ascii(k, waxing);

    let phase_name = format!("{:?}", phase.phase_name);
    let illum = format!("Illuminated: {:.1}%", k * 100.0);
    let elong = format!("Elongation: {:.1}°", to_deg(phase.elongation));
    let pos_angle = format!("Bright limb PA: {:.1}°", to_deg(phase.position_angle));

    let content: Vec<Line> = vec![
        Line::from(""),
        // ASCII moon (centered)
        Line::from(Span::styled(
            format!("{:^width$}", lines[0], width = inner.width as usize),
            Style::default().fg(Color::Yellow),
        )),
        Line::from(Span::styled(
            format!("{:^width$}", lines[1], width = inner.width as usize),
            Style::default().fg(Color::Yellow),
        )),
        Line::from(Span::styled(
            format!("{:^width$}", lines[2], width = inner.width as usize),
            Style::default().fg(Color::Yellow),
        )),
        Line::from(Span::styled(
            format!("{:^width$}", lines[3], width = inner.width as usize),
            Style::default().fg(Color::Yellow),
        )),
        Line::from(Span::styled(
            format!("{:^width$}", lines[4], width = inner.width as usize),
            Style::default().fg(Color::Yellow),
        )),
        Line::from(""),
        Line::from(Span::styled(
            format!("  {phase_name}"),
            Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(format!("  {illum}")),
        Line::from(format!("  {elong}")),
        Line::from(format!("  {pos_angle}")),
    ];

    let para = Paragraph::new(content);
    f.render_widget(para, inner);
}

/// Build a 5-line ASCII art representation of the moon phase.
/// `k` is illuminated fraction (0..1), `waxing` is true if waxing.
#[allow(clippy::needless_range_loop)]
fn build_moon_ascii(k: f64, waxing: bool) -> Vec<String> {
    // 5 lines, ~11 chars wide
    // We use a simple approach: the moon disk is a grid of cells.
    // Each cell is '#' if illuminated, '.' if dark, ' ' if outside the disk.
    let rows = 5;
    let cols = 11;
    let mut grid = vec![vec![' '; cols]; rows];

    // Disk: circle centered at (2, 5) with radius 2.5
    let cx = 5.0_f64;
    let cy = 2.0_f64;
    let r = 2.3_f64;

    for y in 0..rows {
        for x in 0..cols {
            let dx = x as f64 - cx;
            let dy = (y as f64 - cy) * 2.0; // scale y to match character aspect
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= r {
                // Inside the disk. Determine if illuminated.
                // The terminator is at x = cx + offset, where offset depends on k.
                // For waxing: right side illuminated. terminator at x = cx + (1 - 2k) * r
                // For waning: left side illuminated. terminator at x = cx - (1 - 2k) * r
                let terminator_offset = (1.0 - 2.0 * k) * r;
                let terminator_x = if waxing {
                    cx + terminator_offset
                } else {
                    cx - terminator_offset
                };
                let illuminated = if waxing {
                    x as f64 >= terminator_x
                } else {
                    x as f64 <= terminator_x
                };
                grid[y][x] = if illuminated { '#' } else { '.' };
            }
        }
    }

    grid.iter().map(|row| row.iter().collect()).collect()
}

/// Draw the info panel with observer coordinates and time.
fn draw_info(
    f: &mut ratatui::Frame<'_>,
    area: Rect,
    observer: &ObserverPosition,
    (year, month, day, hour, minute, second): (i32, u32, u32, u32, u32, u32),
    pos: &lunar_position::LunarPosition,
    above_horizon: bool,
) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title("Observer Info")
        .title_alignment(Alignment::Center);

    let inner = block.inner(area);
    f.render_widget(block, area);

    let lat_deg = to_deg(observer.latitude);
    let lon_deg = to_deg(observer.longitude);
    let az_deg = normalize_deg(to_deg(pos.azimuth));
    let el_deg = to_deg(pos.elevation);

    let status = if above_horizon {
        Span::styled("● Above horizon", Style::default().fg(Color::Green))
    } else {
        Span::styled("● Below horizon", Style::default().fg(Color::Red))
    };

    let compass = if !(22.5..337.5).contains(&az_deg) {
        "N"
    } else if az_deg < 67.5 {
        "NE"
    } else if az_deg < 112.5 {
        "E"
    } else if az_deg < 157.5 {
        "SE"
    } else if az_deg < 202.5 {
        "S"
    } else if az_deg < 247.5 {
        "SW"
    } else if az_deg < 292.5 {
        "W"
    } else {
        "NW"
    };

    let content: Vec<Line> = vec![
        Line::from(""),
        Line::from(vec![
            Span::raw("  Location: "),
            Span::styled(
                format!("{lat_deg:.4}°, {lon_deg:.4}°"),
                Style::default().fg(Color::Cyan),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("  Time: "),
            Span::styled(
                format!("{year}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02} UTC"),
                Style::default().fg(Color::Cyan),
            ),
        ]),
        Line::from(""),
        Line::from(vec![Span::raw("  Status: "), status]),
        Line::from(""),
        Line::from(vec![
            Span::raw("  Azimuth: "),
            Span::styled(
                format!("{az_deg:.1}° ({compass})"),
                Style::default().fg(Color::Yellow),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("  Elevation: "),
            Span::styled(
                format!("{el_deg:.1}°"),
                Style::default().fg(Color::Yellow),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("  Distance: "),
            Span::styled(
                format!("{:.0} km", pos.distance_km),
                Style::default().fg(Color::Yellow),
            ),
        ]),
    ];

    let para = Paragraph::new(content);
    f.render_widget(para, inner);
}

/// Draw a progress bar for moon illumination.
fn draw_illumination_bar(f: &mut ratatui::Frame<'_>, area: Rect, k: f64) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title("Illuminated Fraction")
        .title_alignment(Alignment::Center);

    let inner = block.inner(area);
    f.render_widget(block, area);

    let gauge = Gauge::default()
        .block(Block::default().padding(Padding::new(1, 1, 0, 0)))
        .gauge_style(Style::default().fg(Color::Yellow).bg(Color::Black))
        .percent((k * 100.0).round() as u16);

    f.render_widget(gauge, inner);
}

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    observer: ObserverPosition,
) -> io::Result<()> {
    loop {
        let (year, month, day, hour, minute, second) = now_utc();
        let dt = julian::DateTime::new(year, month, day, hour, minute, second);
        let jd = julian::julian_day(&dt);
        let phase = lunar_phase(jd);
        let pos = moon_position(&observer, year, month, day, hour, minute, second);
        let el_deg = to_deg(pos.elevation);
        let above_horizon = el_deg > 0.0;

        terminal.draw(|f| {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),   // title
                    Constraint::Min(10),     // horizon + side panels
                    Constraint::Length(3),   // illumination bar
                    Constraint::Length(1),   // help line
                ])
                .split(f.area());

            // Title bar.
            let title = Paragraph::new(vec![Line::from(Span::styled(
                "  ☾ Moon Unit — Live Lunar Position",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ))])
            .alignment(Alignment::Center)
            .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::DarkGray)));
            f.render_widget(title, chunks[0]);

            // Main content: horizon (left) + info/phase (right).
            let main = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(60), Constraint::Percentage(40)])
                .split(chunks[1]);

            // Right side: info (top) + phase (bottom).
            let right = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(8), Constraint::Min(10)])
                .split(main[1]);

            draw_horizon(f, main[0], normalize_deg(to_deg(pos.azimuth)), el_deg, above_horizon);
            draw_info(f, right[0], &observer, (year, month, day, hour, minute, second), &pos, above_horizon);
            draw_phase(f, right[1], &phase);

            // Illumination bar.
            draw_illumination_bar(f, chunks[2], phase.illuminated_fraction);

            // Help line.
            let help = Paragraph::new("  Press Q or Esc to quit | Updates every 5 seconds")
                .style(Style::default().fg(Color::DarkGray));
            f.render_widget(help, chunks[3]);
        })?;

        // Poll for events with a 5s timeout.
        if event::poll(Duration::from_secs(5))?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            match key.code {
                KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => {
                    return Ok(());
                }
                _ => {}
            }
        }
    }
}

fn main() -> io::Result<()> {
    let observer = observer_from_env();

    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = run_app(&mut terminal, observer);

    // Restore terminal.
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_timestamp_to_utc_epoch() {
        // 1970-01-01 00:00:00 UTC = epoch 0
        assert_eq!(timestamp_to_utc(0), (1970, 1, 1, 0, 0, 0));
    }

    #[test]
    fn test_timestamp_to_utc_j2000() {
        // 2000-01-01 12:00:00 UTC = 946728000
        assert_eq!(timestamp_to_utc(946728000), (2000, 1, 1, 12, 0, 0));
    }

    #[test]
    fn test_timestamp_to_utc_full_moon_2024() {
        // 2024-07-21 10:17:00 UTC = 1721557020
        assert_eq!(timestamp_to_utc(1721557020), (2024, 7, 21, 10, 17, 0));
    }

    #[test]
    fn test_timestamp_to_utc_current() {
        // 2026-07-15 01:02:00 UTC = 1784077320
        assert_eq!(timestamp_to_utc(1784077320), (2026, 7, 15, 1, 2, 0));
    }

    #[test]
    fn test_env_defaults_minneapolis() {
        // Ensure the constant matches Minneapolis, MN
        assert!((DEFAULT_LAT - 44.9778).abs() < 0.001);
        assert!((DEFAULT_LON - (-93.2650)).abs() < 0.001);
    }
}
