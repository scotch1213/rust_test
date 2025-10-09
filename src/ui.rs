slint::slint! {
    import { Button, VerticalBox, HorizontalBox, StandardButton } from "std-widgets.slint";

    export component MainWindow inherits Window {
        width: 600px;
        height: 400px;

        in-out property <string> file_name;
        in-out property <string> file_content;

        in-out property <bool> about_open;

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
            text: file_content == "" ? "Hello, World!" : file_content;
            color: blue;
            font-size: 24px;
            horizontal-alignment: center;
            vertical-alignment: center;
        }
    }

     export component AboutDialog inherits Dialog  {
        width: 340px;
        height: 200px;
        title: "About";

        callback accept_clicked();
        
        VerticalBox {
            spacing: 12px;
            padding: 16px;

            Text {
                text: "About";
                font-size: 18px;
                horizontal-alignment: center;
            }

            Text {
                text: "Sample Text Viewer with Slint\n(Press OK to close)";
                horizontal-alignment: center;
            }

            StandardButton {
                kind: ok;
                clicked => { accept_clicked(); }
            }
        }
    }
}
