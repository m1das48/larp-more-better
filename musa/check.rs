// Standalone catalog/constant buffer test. Run in a scratch directory with musa-shaders/.
use larp_ingame_ui::settings::{Rows, SettingId, Settings, Tab, row_disabled_reason};
#[path = "../crates/larp-gpu/src/musa.rs"]
mod musa;
mod hdr {
    pub fn musa_display() -> Option<(f32, [[f32; 2]; 3])> {
        None
    }
}
#[test]
fn all_controls() {
    let settings = Settings::defaults();
    let rows = Rows::for_tab(Tab::DisplayHdr, false);
    let list: Vec<_> = rows
        .as_slice()
        .iter()
        .filter_map(|&id| id.musa_index().map(|i| (i, id)))
        .collect();
    assert_eq!(list.len(), 23);
    assert_eq!(Rows::search("RenoDX", false).len(), 23);
    for (n, (index, id)) in list.iter().copied().enumerate() {
        assert_eq!(n, index);
        assert_eq!(id.spec().id, id);
        assert_eq!(settings.get(id), musa::get(n));
        assert_eq!(row_disabled_reason(&settings, id), None);
        let last = id.spec().options.len() as u16 - 1;
        assert!(musa::set(n, last));
        assert_eq!(musa::get(n), last);
        assert!(!musa::set(n, last + 1));
        assert!(musa::set(n, settings.get(id)));
    }
    for (mode, disabled) in [(0, 12), (1, 9), (2, 0), (3, 5), (4, 10)] {
        let v = settings.with(SettingId::MusaToneMapType, mode);
        let count = list
            .iter()
            .filter(|(_, id)| row_disabled_reason(&v, *id).is_some())
            .count();
        assert_eq!(count, disabled, "mode {mode}");
    }
    musa::save().unwrap();
    musa::save().unwrap();
}
