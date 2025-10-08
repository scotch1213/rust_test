use slint::ComponentHandle;
mod ui;
use ui::MainWindow;

fn main() -> Result<(), slint::PlatformError> {
    let app = MainWindow::new()?;

    app.on_app_exit(|| {
        let _ = slint::quit_event_loop();
    });

    app.run()
}