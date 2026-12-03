use crate::sxml::parser::{ConstructionError, Property, SlateContext, SLATE_NAMESPACE};
use crate::{Color, Component, Length, PointerEvent, Renderer, ScaleScope, Size};
use std::{cell::Cell, rc::Rc};

struct Border {
    child: Box<dyn Component>,
    background: Color,
    pressed_outline: Option<(Rc<Cell<bool>>, Color)>,
    inset: f32,
    horizontal_padding: f32,
    min_height: f32,
    width: f32,
    height: f32,
    child_x: f32,
    child_y: f32,
}

pub(crate) fn register(context: &mut SlateContext) {
    context.register_bound_factory(SLATE_NAMESPACE, "Border", |element, bindings| {
        let background = element
            .take_property("", "Background")
            .map(parse_color)
            .transpose()?
            .unwrap_or(Color::TRANSPARENT);
        let pressed_outline = element
            .take_property("", "PressedBorderBrush")
            .map(|property| {
                Ok((
                    bindings.template_pressed(&property)?,
                    parse_color(property)?,
                ))
            })
            .transpose()?;
        let inset = number(element.take_property("", "BorderInset"))?;
        let horizontal_padding = number(element.take_property("", "HorizontalPadding"))?;
        let min_height = number(element.take_property("", "MinHeight"))?;
        let mut children = element.take_children()?.into_iter();
        let child = children
            .next()
            .ok_or_else(|| element.token.error("Border requires one child"))?;
        if let Some(extra) = children.next() {
            return Err(extra.token.error("Border accepts one child"));
        }
        Ok(Box::new(Border {
            child: child.into_component(),
            background,
            pressed_outline,
            inset,
            horizontal_padding,
            min_height,
            width: 0.,
            height: 0.,
            child_x: 0.,
            child_y: 0.,
        }))
    });
}

pub(super) fn parse_color(property: Property) -> Result<Color, ConstructionError> {
    let rgb = property
        .value
        .strip_prefix('#')
        .filter(|value| value.len() == 6 && value.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .and_then(|value| u32::from_str_radix(value, 16).ok())
        .ok_or_else(|| property.token.error("expected a color in #RRGGBB format"))?;
    Ok(Color::from_rgb(
        (rgb >> 16) as u8,
        (rgb >> 8) as u8,
        rgb as u8,
    ))
}

fn number(property: Option<Property>) -> Result<f32, ConstructionError> {
    let Some(property) = property else {
        return Ok(0.);
    };
    property
        .value
        .parse::<f32>()
        .ok()
        .filter(|value| value.is_finite() && *value >= 0.)
        .ok_or_else(|| {
            property
                .token
                .error("expected a finite nonnegative number of logical units")
        })
}

impl Component for Border {
    fn pointer(&mut self, event: PointerEvent) -> bool {
        self.child
            .pointer(event.relative_to(self.child_x, self.child_y))
    }

    fn measure(&self, available: Size<f32>, scale: ScaleScope) -> Size<f32> {
        let desired = self.child.measure(available, scale);
        Size::new_units(
            scale.to_units_horizontal::<_, f32>(desired.width) + 2. * self.horizontal_padding,
            scale
                .to_units_vertical::<_, f32>(desired.height)
                .max(self.min_height),
        )
    }

    fn arrange(&mut self, given: Size<f32>, scale: ScaleScope) -> Size<f32> {
        self.width = scale.to_units_horizontal::<_, f32>(given.width).max(0.);
        self.height = scale.to_units_vertical::<_, f32>(given.height).max(0.);
        let preferred = self.child.measure(given, scale);
        let width = scale
            .to_units_horizontal::<_, f32>(preferred.width)
            .clamp(0., self.width);
        let height = scale
            .to_units_vertical::<_, f32>(preferred.height)
            .clamp(0., self.height);
        let arranged = self.child.arrange(Size::new_units(width, height), scale);
        self.child_x = (self.width - scale.to_units_horizontal::<_, f32>(arranged.width)) / 2.;
        self.child_y = (self.height - scale.to_units_vertical::<_, f32>(arranged.height)) / 2.;
        given
    }

    fn render(&self, renderer: &mut dyn Renderer, scale: ScaleScope) {
        if self.width <= 0. || self.height <= 0. {
            return;
        }
        if self.background != Color::TRANSPARENT {
            renderer.draw_rectangle(
                scale,
                Length::Units(0.),
                Length::Units(0.),
                Length::Units(self.width),
                Length::Units(self.height),
                self.background,
            );
        }
        if let Some((pressed, color)) = &self.pressed_outline {
            if pressed.get() {
                draw_outline(renderer, scale, self.width, self.height, self.inset, *color);
            }
        }
        renderer.translate(
            scale,
            Length::Units(self.child_x),
            Length::Units(self.child_y),
        );
        self.child.render(renderer, scale);
        renderer.translate(
            scale,
            Length::Units(-self.child_x),
            Length::Units(-self.child_y),
        );
    }
}

pub(super) fn draw_outline(
    renderer: &mut dyn Renderer,
    scale: ScaleScope,
    width: f32,
    height: f32,
    inset: f32,
    color: Color,
) {
    let stroke = 1_f32.min(width.min(height));
    let inset = inset.min((width.min(height) - stroke) / 2.);
    let inner_width = width - 2. * inset;
    let inner_height = height - 2. * (inset + stroke);
    let mut draw = |x, y, width, height| {
        renderer.draw_rectangle(
            scale,
            Length::Units(x),
            Length::Units(y),
            Length::Units(width),
            Length::Units(height),
            color,
        );
    };
    draw(inset, inset, inner_width, stroke);
    draw(inset, height - inset - stroke, inner_width, stroke);
    if inner_height > 0. {
        draw(inset, inset + stroke, stroke, inner_height);
        draw(width - inset - stroke, inset + stroke, stroke, inner_height);
    }
}
