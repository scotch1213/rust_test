slint::slint! {
    export component MainWindow inherits Window {
        width: 300px;
        height: 200px;

        Text {
            text: "Hello, World!";
            color: blue;
            font-size: 24px;
            horizontal-alignment: center;
            vertical-alignment: center;
        }
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let app = MainWindow::new()?;
    app.run()
}