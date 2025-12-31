use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    prelude::*,
    widgets::{Block, Borders, Paragraph},
};
use std::{fs, io, process::Command};

// Definiamo il percorso del file di configurazione "separato"
const CONFIG_PATH: &str = "/home/sciau/.config/hypr/configs/test_hyprtui.conf";  //TODO: Change ti absolute path in relative path

struct App {
    gaps_in: i32,
    should_quit: bool,
}

impl App {
    fn new() -> Self {
        Self {
            gaps_in: 5, // Valore iniziale di default
            should_quit: false,
        }
    }

    // 1. Logica Live: Chiama hyprctl immediatamente
    fn update_hyprland(&self) {
        // Esegue: hyprctl keyword general:gaps_in X
        let _ = Command::new("hyprctl")
            .arg("keyword")
            .arg("general:gaps_in")
            .arg(self.gaps_in.to_string())
            .output(); // Ignoriamo l'output per semplicità
    }

    // 2. Logica Persistenza: Scrive su file
    fn save_to_file(&self) -> Result<()> {
        let content = format!(
            "# Configurazione generata da Rust TUI\ngeneral:gaps_in = {}\n",
            self.gaps_in
        );
        fs::write(CONFIG_PATH, content)?;
        Ok(())
    }
}

fn main() -> Result<()> {
    // --- Setup del Terminale ---
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // --- Loop dell'Applicazione ---
    let mut app = App::new();
    
    // Applichiamo subito il valore iniziale all'avvio
    app.update_hyprland();

    loop {
        terminal.draw(|f| ui(f, &app))?;

        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Char('q') => app.should_quit = true,
                    KeyCode::Char('s') => {
                        if let Err(e) = app.save_to_file() {
                            // In un'app reale mostreresti un popup di errore
                            eprintln!("Errore salvataggio: {}", e);
                        }
                    },
                    KeyCode::Up => {
                        app.gaps_in += 1;
                        app.update_hyprland(); // Live update
                    }
                    KeyCode::Down => {
                        if app.gaps_in > 0 {
                            app.gaps_in -= 1;
                            app.update_hyprland(); // Live update
                        }
                    }
                    _ => {}
                }
            }
        }

        if app.should_quit {
            break;
        }
    }

    // --- Ripristino del Terminale ---
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    println!("Configurazione terminata. File salvato in: {}", CONFIG_PATH);
    Ok(())
}

// Funzione di rendering della UI
fn ui(f: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(1),
            Constraint::Length(3),
        ])
        .split(f.area());

    let title = Paragraph::new("Hyprland Rust Configurator")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .block(Block::default().borders(Borders::ALL));
    
    let content_text = format!("\nGaps In attuali: {}\n\nUsa FRECCIA SU/GIU per modificare.", app.gaps_in);
    let content = Paragraph::new(content_text)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL).title("Impostazioni"));

    let footer = Paragraph::new("Prem 'S' per Salvare | 'Q' per Uscire")
        .style(Style::default().fg(Color::Yellow))
        .block(Block::default().borders(Borders::ALL));

    f.render_widget(title, chunks[0]);
    f.render_widget(content, chunks[1]);
    f.render_widget(footer, chunks[2]);
}