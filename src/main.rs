use slint::ComponentHandle;
mod ui;
use ui::{MainWindow, AboutDialog};

fn main() -> Result<(), slint::PlatformError> {
    println!("Hello, world!");
    let app = MainWindow::new()?;
    let about = AboutDialog::new()?;
    
    let app_weak = app.as_weak();
    
    // About
    {
        let about_w = about.as_weak();
        app.on_app_about(move || {
            if let Some(about) = about_w.upgrade() {
                let _ = about.show();
            }
        });
    }

    {
        let about_w2 = about.as_weak();
        about.on_accept_clicked(move || {
            if let Some(about) = about_w2.upgrade() {
                let _ = about.hide();
            }
        });
    }

    app.on_app_exit(|| {
        let _ = slint::quit_event_loop();
    });

    app.run()
}