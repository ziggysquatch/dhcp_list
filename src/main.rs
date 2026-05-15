use color_eyre::Result;
use crossterm::event::{self, KeyCode};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Row, Cell, Table, TableState};
use ratatui::Frame;
use dhcp_list::Config;
use dhcp_list::{get_connected,ssh_read_file,parse_file_to_table};
use std::{env,process};

fn main() -> Result<()> {
    color_eyre::install()?;
    let args: Vec<String> = env::args().collect();

    // Use arguments or prompt for connection info to dhcp server
    let config = Config::build(&args).unwrap_or_else(|err| {
        println!("Problem parsing arguments: {err}");
        process::exit(1);
    });

    // Connect using arguments or prompts from config
    let ssh_session = get_connected(config);
    // Read the leases file
    let file = ssh_read_file(ssh_session.expect("oops"));
    // put contents of file into a Vec
    let table_vec = parse_file_to_table(&file);

    let mut table_state = TableState::default();
    table_state.select_first();
    table_state.select_first_column();
    ratatui::run(|terminal| loop {
        terminal.draw(|frame| render(frame, &mut table_state, table_vec.clone()))?;
        if let Some(key) = event::read()?.as_key_press_event() {
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => return Ok(()),
                KeyCode::Char('j') | KeyCode::Down => table_state.select_next(),
                KeyCode::Char('k') | KeyCode::Up => table_state.select_previous(),
                KeyCode::Char('l') | KeyCode::Right => table_state.select_next_column(),
                KeyCode::Char('h') | KeyCode::Left => table_state.select_previous_column(),
                KeyCode::Char('g') => table_state.select_first(),
                KeyCode::Char('G') => table_state.select_last(),
                _ => {}
            }
        }
    })
}

/// Render the UI with a table.
fn render(frame: &mut Frame, table_state: &mut TableState, table_vec: Vec<Vec<&str>>) {
    let layout = Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).spacing(1);
    let [top, main] = frame.area().layout(&layout);

    let title = Line::from_iter([
        Span::from("DHCP Leases on the squatch network").bold(),
        Span::from(" (Press 'q' to quit and arrow keys to navigate)"),
    ]);
    frame.render_widget(title.centered(), top);

    render_table(frame, main, table_state, table_vec);
}

/// Render a table with some rows and columns.
pub fn render_table(frame: &mut Frame, area: Rect, table_state: &mut TableState, table_vec: Vec<Vec<&str>>) {
    let header = Row::new(["Expiry", "MAC Address", "IP Adress", "Hostname", "Client ID"])
        .style(Style::new().bold())
        .bottom_margin(1);

// Create rows from the Vec read from the leases file on the dhcp server
    let rows = table_vec.iter().map(|row_data| {
        Row::new(
            row_data.iter().map(|cell_data| Cell::from(cell_data.clone()))
        )
    });

    //Chopper shouldn't be hard coded here but whatevs
    let footer = Row::new([
        "--Chopper--",
        "",
        "War Crimes.",
    ]);
    let widths = [
        Constraint::Percentage(20),
        Constraint::Percentage(20),
        Constraint::Percentage(20),
        Constraint::Percentage(20),
        Constraint::Percentage(20),
    ];
    let table = Table::new(rows, widths)
        .header(header)
        .footer(footer.italic())
        .column_spacing(1)
        .style(Color::White)
        //.row_highlight_style(Style::new().on_black().bold().yellow())
        .row_highlight_style(Style::new().reversed().yellow())
        //.column_highlight_style(Color::Gray)
        //.cell_highlight_style(Style::new().reversed().yellow())
        .highlight_symbol("🌀 ");

    frame.render_stateful_widget(table, area, table_state);
}
