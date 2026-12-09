use super::Fixture;
use crate::store::Msg;
use iced::advanced::Widget as _;

use shadcn_iced::item::{Variant, item};
use shadcn_iced::primitive::typeset::{TABULAR_NUMS, typeset};
use shadcn_iced::spinner::spinner;

use iced::Center;
use iced::widget::{container, row};

pub fn get(id: &str) -> Option<Fixture> {
    Some(match id {
        "sizes" => Fixture::new(|_| {
            row![
                iced::Element::from(spinner().size(12.0)),
                iced::Element::from(spinner()),
                iced::Element::from(spinner().size(24.0)),
                iced::Element::from(spinner().size(32.0)),
            ]
            .spacing(24)
            .align_y(Center)
            ._boxed()
        }),
        "item" => Fixture::new(|_| {
            container(iced::Element::from(
                item::<Msg>("Processing payment...")
                    .media(iced::Element::from(spinner()))
                    .action(
                        // `text-sm tabular-nums`
                        typeset("$100.00")
                            .size(14)
                            .line_height(iced::Pixels(20.0))
                            .feature(TABULAR_NUMS),
                    )
                    .variant(Variant::Muted),
            ))
            .width(iced::Length::Fit.max(320))
            ._boxed()
        }),
        _ => return None,
    })
}
