slint::slint! {
    export component MainWindow inherits Window {
        width: 300px;
        height: 200px;

        MenuBar {
            // 1. File
            Menu {
                title: "File";
                MenuItem { title: "Open"; activated => { file-open(); } }
                MenuItem { title: "Exit";   activated => { app-exit(); } }
            }
            // 2. Edit
            Menu {
                title: "Edit";
            }
            // 3. Help
            Menu {
                title: "Help";
                MenuItem { title: "About"; activated => { app-about(); } }
            }
        }

        callback file-open();
        callback app-exit();
        callback app-about();

        Text {
            text: "Hello, World!";
            color: blue;
            font-size: 24px;
            horizontal-alignment: center;
            vertical-alignment: center;
        }
    }
}
