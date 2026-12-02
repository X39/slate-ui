use crate::sxml::parser::{SlateContext, SLATE_NAMESPACE};
use crate::{Component, Length, PointerEvent, Renderer, ScaleScope, Size};

struct Row {
    content: Box<dyn Component>,
    top: f32,
}

/// Places children from top to bottom in document order.
pub struct StackPanel {
    rows: Vec<Row>,
}

impl StackPanel {
    pub(crate) fn register(context: &mut SlateContext) {
        context.register_factory(SLATE_NAMESPACE, "StackPanel", |element| {
            let rows = element
                .take_children()?
                .into_iter()
                .map(|child| Row {
                    content: child.into_component(),
                    top: 0.0,
                })
                .collect();
            Ok(Box::new(Self { rows }))
        });
    }
}

impl Component for StackPanel {
    fn measure(&self, available: Size<f32>, scale: ScaleScope) -> Size<f32> {
        let mut width: f32 = 0.0;
        let mut height = 0.0;
        for row in &self.rows {
            let desired = row.content.measure(available, scale);
            width = width.max(scale.to_units_horizontal::<_, f32>(desired.width));
            height += scale.to_units_vertical::<_, f32>(desired.height);
        }
        Size::new_units(width, height)
    }

    fn arrange(&mut self, given: Size<f32>, scale: ScaleScope) -> Size<f32> {
        let width = scale.to_units_horizontal::<_, f32>(given.width).max(0.0);
        let height = scale.to_units_vertical::<_, f32>(given.height).max(0.0);
        let mut top = 0.0;
        for row in &mut self.rows {
            let remaining = (height - top).max(0.0);
            let desired = row
                .content
                .measure(Size::new_units(width, remaining), scale);
            let allocated = scale
                .to_units_vertical::<_, f32>(desired.height)
                .clamp(0.0, remaining);
            row.top = top;
            row.content
                .arrange(Size::new_units(width, allocated), scale);
            top += allocated;
        }
        given
    }

    fn render(&self, renderer: &mut dyn Renderer, scale: ScaleScope) {
        for row in &self.rows {
            renderer.translate(scale, Length::Units(0.0), Length::Units(row.top));
            row.content.render(renderer, scale);
            renderer.translate(scale, Length::Units(0.0), Length::Units(-row.top));
        }
    }

    fn pointer(&mut self, event: PointerEvent) -> bool {
        let mut changed = false;
        for row in &mut self.rows {
            changed |= row.content.pointer(event.relative_to(0.0, row.top));
        }
        changed
    }
}
