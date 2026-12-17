use crate::windows::Own;

pub const WINDOWS: Own = Own {
    product: "Zikaron",
    publisher: "Kaptonia",
    folder: "Zikaron",
    menu: "Zikaron",
    registry: r"Software\Kaptonia\Zikaron",
    upgrade: "744ADADB-C721-49D5-ADE3-A196D261B523",
    menu_id: "D4ABF38D-6391-4CF5-B6B7-C68B239AED98",
    desktop_id: "6903D434-11BC-418C-A099-7A5E9A07E447",
    machine_path_id: "99C9E157-2FA1-4845-A65A-C2E717981515",
    user_path_id: "75675B54-C9A5-498C-ABDF-CB34984A24D2",
    url: "https://github.com/kaptonia/zikaron",
    stem: "ZIKARON",
    window_exe: "zikaron-desk.exe",
    cli_exe: "zikaron.exe",
    data: "ZIKARON",
    licences: LICENCES,
};

pub const LICENCES: &[&str] = &["LICENSE-NOTICE", "LICENSE", "LICENSE-CC0"];
