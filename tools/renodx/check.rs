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
    assert_eq!(list.len(), 25);
    assert_eq!(Rows::search("RenoDX", false).len(), 25);
    let order: Vec<_> = (0..5).chain(21..25).chain(5..21).collect();
    assert_eq!(list.iter().map(|p| p.0).collect::<Vec<_>>(), order);
    assert_eq!(Rows::search("RenoDX", false).as_slice(), list.iter().map(|p| p.1).collect::<Vec<_>>());
    for (n, id) in list.iter().copied() {
        assert_eq!(id.spec().id, id);
        assert_eq!(settings.get(id), renodx::get(n));
        assert_eq!(row_disabled_reason(&settings, id).is_some(), n >= 21);
        let last = id.spec().options.len() as u16 - 1;
        assert!(renodx::set(n, last));
        assert_eq!(renodx::get(n), last);
        assert!(!renodx::set(n, last + 1));
        assert!(renodx::set(n, settings.get(id)));
    }
    for (mode, disabled) in [(0, 14), (1, 11), (2, 4), (3, 3), (4, 12)] {
        let v = settings.with(SettingId::MusaToneMapType, mode);
        let count = list
            .iter()
            .filter(|(_, id)| row_disabled_reason(&v, *id).is_some())
            .count();
        assert_eq!(count, disabled, "mode {mode}");
    }
    assert_eq!(&SettingId::MusaToneMapType.spec().options[3..], &["psychoV", "SDR"]);
    for (row, shader) in [(3, 5.), (4, 4.)] {
        assert!(renodx::set(3, row));
        assert_eq!(renodx::get(3), row);
        assert_eq!(f32::from_bits(renodx::constants()[3]), shader);
    }
    let custom = settings.with(SettingId::MusaToneMapType, 3);
    assert_eq!(custom.get(SettingId::MusaMatchAbove), 0);
    let length = SettingId::MusaTransitionEV;
    assert_eq!(length.spec().options[custom.get(length) as usize], "2.5");
    assert_eq!(length.spec().options.len(), 46);
    for (step, label) in length.spec().options.iter().enumerate() {
        assert_eq!(*label, format!("{:.1}", (step + 5) as f32 / 10.));
    }
    let off = custom.with(SettingId::MusaMatchBelow, 0);
    assert!(row_disabled_reason(&off, SettingId::MusaMatchAbove).is_some());
    assert!(row_disabled_reason(&off, SettingId::MusaTransitionEV).is_some());
    assert!(row_disabled_reason(&custom.with(SettingId::MusaMatchAbove, 1), SettingId::MusaTransitionEV).is_some());
    renodx::save().unwrap();
    renodx::save().unwrap();
}
