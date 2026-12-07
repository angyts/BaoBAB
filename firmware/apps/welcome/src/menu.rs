//! Hardware-independent hierarchical Welcome menu model.
//! The device adapter owns rendering and input. This model never invokes tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuPage { Home, HardwareTests, SystemInfo, BirdPlayground, Integrity, Results, TestInstructions }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAction { None, Open(MenuPage), RunButtons, RunHaptic, RunDisplay, RunMotion, RunAudio, RunIntegrity }

const HOME: [MenuAction; 5] = [
    MenuAction::Open(MenuPage::BirdPlayground),
    MenuAction::Open(MenuPage::SystemInfo),
    MenuAction::Open(MenuPage::HardwareTests),
    MenuAction::Open(MenuPage::Integrity),
    MenuAction::Open(MenuPage::Results),
];
const HARDWARE: [MenuAction; 5] = [
    MenuAction::RunButtons, MenuAction::RunHaptic, MenuAction::RunDisplay,
    MenuAction::RunMotion, MenuAction::RunAudio,
];

pub struct MenuModel { page: MenuPage, selected: usize, parent: MenuPage, parent_selected: usize, pending_action: MenuAction }
impl MenuModel {
    pub const fn new() -> Self { Self { page: MenuPage::Home, selected: 0, parent: MenuPage::Home, parent_selected: 0, pending_action: MenuAction::None } }
    pub const fn page(&self) -> MenuPage { self.page }
    pub const fn selected(&self) -> usize { self.selected }
    pub fn entries(&self) -> &'static [&'static str] {
        match self.page {
            MenuPage::Home => &["Bird playground", "System information", "Hardware tests", "System integrity", "Test results"],
            MenuPage::HardwareTests => &["Buttons", "Haptic motor", "E-paper display", "Motion sensor", "Audio"],
            MenuPage::SystemInfo => &["Device", "Software", "Memory and provenance"],
            MenuPage::BirdPlayground => &["Return to home"],
            MenuPage::Integrity => &["Run integrity checks", "Return to home"],
            MenuPage::Results => &["Return to home"],
            MenuPage::TestInstructions => &["Start test", "Back"],
        }
    }
    pub fn up(&mut self) { let n=self.entries().len(); if n>0 { self.selected=(self.selected+n-1)%n; } }
    pub fn down(&mut self) { let n=self.entries().len(); if n>0 { self.selected=(self.selected+1)%n; } }
    pub fn back(&mut self) -> MenuAction {
        self.page = match self.page {
            MenuPage::Home => MenuPage::Home,
            MenuPage::HardwareTests | MenuPage::SystemInfo | MenuPage::BirdPlayground | MenuPage::Integrity | MenuPage::Results => MenuPage::Home,
            MenuPage::TestInstructions => { self.selected=self.parent_selected; self.parent },
        };
        self.selected=0; MenuAction::Open(self.page)
    }
    pub fn select(&mut self) -> MenuAction {
        let action = match self.page {
            MenuPage::Home => HOME[self.selected.min(HOME.len()-1)],
            MenuPage::HardwareTests => HARDWARE[self.selected.min(HARDWARE.len()-1)],
            MenuPage::SystemInfo => MenuAction::Open(MenuPage::SystemInfo),
            MenuPage::BirdPlayground | MenuPage::Results => return self.back(),
            MenuPage::Integrity => if self.selected==0 { MenuAction::RunIntegrity } else { return self.back(); },
            MenuPage::TestInstructions => { if self.selected==0 { return self.pending_action; } else { return self.back(); } },
        };
        if let MenuAction::Open(page)=action { self.page=page; self.selected=0; }
        else if matches!(action, MenuAction::RunButtons|MenuAction::RunHaptic|MenuAction::RunDisplay|MenuAction::RunMotion|MenuAction::RunAudio) {
            self.parent=self.page; self.parent_selected=self.selected; self.pending_action=action; self.page=MenuPage::TestInstructions; self.selected=0;
        }
        action
    }
}
impl Default for MenuModel { fn default()->Self { Self::new() } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn home_and_hardware_hierarchy() {
        let mut m=MenuModel::new();
        assert_eq!(m.page(),MenuPage::Home);
        m.down(); assert_eq!(m.selected(),1);
        m.down(); assert_eq!(m.select(),MenuAction::Open(MenuPage::HardwareTests));
        assert_eq!(m.page(),MenuPage::HardwareTests);
        assert_eq!(m.select(),MenuAction::RunButtons);
        assert_eq!(m.page(),MenuPage::TestInstructions);
        assert_eq!(m.select(),MenuAction::RunButtons);
        assert_eq!(m.back(),MenuAction::Open(MenuPage::HardwareTests));
    }
    #[test] fn wraps_selection_and_back_returns_home() {
        let mut m=MenuModel::new();
        m.up(); assert_eq!(m.selected(),4);
        assert_eq!(m.back(),MenuAction::Open(MenuPage::Home));
    }
}
