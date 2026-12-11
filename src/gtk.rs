use adw::prelude::*;
use relm4::prelude::*;

use crate::{
    common,
    dbus::{ManagerProxy, Unit},
};

struct UnitListRow {
    unit: Unit,
}

#[relm4::factory]
impl FactoryComponent for UnitListRow {
    type Init = Unit;
    type Input = ();
    type Output = DynamicIndex;
    type CommandOutput = ();
    type ParentWidget = gtk::ListBox;

    view! {
        gtk::Box {
            set_orientation: gtk::Orientation::Horizontal,
            set_spacing: 12,
            set_margin_all: 8,

            gtk::Label {
                #[watch]
                set_label: &self.unit.name
            },
        }
    }

    fn init_model(
        init: Self::Init,
        _index: &Self::Index,
        _sender: relm4::prelude::FactorySender<Self>,
    ) -> Self {
        Self { unit: init }
    }
}

struct AppModel {
    proxy: ManagerProxy<'static>,
    units: FactoryVecDeque<UnitListRow>,
}

#[derive(Debug)]
enum AppMsg {
    RefreshUnits,
    ItemClicked(DynamicIndex),
}

#[relm4::component(async)]
impl AsyncComponent for AppModel {
    type Init = ManagerProxy<'static>;
    type Input = AppMsg;
    type Output = ();
    type CommandOutput = ();

    view! {
        adw::ApplicationWindow {
            set_title: Some("Services"),
            set_default_height: 720,

            adw::ToolbarView {
                add_top_bar = &adw::HeaderBar {
                    pack_start = &gtk::Button {
                        set_icon_name: "view-refresh-symbolic",
                        set_tooltip_text: Some("Refresh"),
                        connect_clicked => AppMsg::RefreshUnits,
                    }
                },

                gtk::ScrolledWindow {
                    set_hscrollbar_policy: gtk::PolicyType::Never, // Remove the horizontal scrollbar

                    #[local_ref]
                    units_box -> gtk::ListBox {
                        set_margin_top: 24,
                        set_margin_bottom: 24,
                        set_margin_start: 24,
                        set_margin_end: 24,
                        set_selection_mode: gtk::SelectionMode::None,
                        set_css_classes: &["boxed-list"],
                    }
                }
            }
        }
    }

    async fn init(
        init: Self::Init,
        root: Self::Root,
        sender: AsyncComponentSender<Self>,
    ) -> AsyncComponentParts<Self> {
        let model = AppModel {
            proxy: init,
            units: FactoryVecDeque::builder()
                .launch_default()
                .forward(sender.input_sender(), AppMsg::ItemClicked),
        };
        let units_box = model.units.widget();
        let widgets = view_output!();

        sender.input(AppMsg::RefreshUnits); // Load the units for the first time

        AsyncComponentParts { model, widgets }
    }

    async fn update(
        &mut self,
        message: Self::Input,
        _sender: AsyncComponentSender<Self>,
        _root: &Self::Root,
    ) {
        println!("Received message: {:?}", message);
        match message {
            AppMsg::RefreshUnits => {
                let mut units_guard = self.units.guard();
                units_guard.clear();
                for unit in common::reload_units(&self.proxy).await.unwrap() {
                    units_guard.push_back(unit);
                }
            },
            AppMsg::ItemClicked(idx) => println!("{:?}", idx),
        }
    }
}

pub async fn run() {
    let proxy = common::init().await.expect("failed to init D-Bus");

    RelmApp::new("xyz.tangledwires.services-gui")
        .with_args(vec![])
        .run_async::<AppModel>(proxy);
}
