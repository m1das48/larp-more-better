// Standalone catalog/constant buffer test. Run in a scratch directory with musa-shaders/.
use larp_ingame_ui::settings::{Rows, SettingId, Settings, Tab, row_disabled_reason};
#[path = "../../crates/larp-gpu/src/renodx.rs"]
mod renodx;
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
    assert_eq!(list.len(), 21);
    assert_eq!(Rows::search("RenoDX", false).len(), 21);
    for (n, (index, id)) in list.iter().copied().enumerate() {
        assert_eq!(n, index);
        assert_eq!(id.spec().id, id);
        assert_eq!(settings.get(id), renodx::get(n));
        assert_eq!(row_disabled_reason(&settings, id), None);
        let last = id.spec().options.len() as u16 - 1;
        assert!(renodx::set(n, last));
        assert_eq!(renodx::get(n), last);
        assert!(!renodx::set(n, last + 1));
        assert!(renodx::set(n, settings.get(id)));
    }
    for (mode, disabled) in [(0, 10), (1, 7), (2, 0), (3, 3), (4, 3), (5, 8)] {
        let v = settings.with(SettingId::MusaToneMapType, mode);
        let count = list
            .iter()
            .filter(|(_, id)| row_disabled_reason(&v, *id).is_some())
            .count();
        assert_eq!(count, disabled, "mode {mode}");
    }
    assert_eq!(&SettingId::MusaToneMapType.spec().options[3..], &["psychoV", "psychoV (new)", "SDR"]);
    for (row, shader) in [(3, 3.), (4, 5.), (5, 4.)] {
        assert!(renodx::set(3, row));
        assert_eq!(renodx::get(3), row);
        assert_eq!(f32::from_bits(renodx::constants()[3]), shader);
    }
    renodx::save().unwrap();
    renodx::save().unwrap();
}
