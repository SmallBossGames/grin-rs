//! End-to-end tests of the math tool bar actions and modals.
mod common;

use gpui_kit::{AppContext, TestAppContext, px, size};
use grin_app::{dialogs::math, state::CanvasState};
use grin_domain::{
    canvas::{
        CartesianSpaceDTO, ConcatenationAxisDTO, ConcatenationFunctionDTO, Direction,
        services::FunctionCanvasService,
    },
    models::{Color, LineType, Point},
    transforms::{DerivativeAxis, DerivativeType, Transformer},
};

fn setup(
    cx: &mut TestAppContext,
) -> (
    gpui_kit::WindowHandle<gpui_kit::base::Root>,
    gpui_kit::Entity<CanvasState>,
) {
    cx.update(gpui_kit::init);
    cx.update(grin_app::menus::init_menus);
    let (handle, view) = common::open_window(cx, size(px(800.0), px(600.0)), |window, cx| {
        cx.new(|cx| grin_app::GrinView::new(window, cx))
    });
    let canvas = cx.update_entity(&view, |v, _| v.canvas_state().clone());
    (handle, canvas)
}

fn axis(name: &str, direction: Direction) -> ConcatenationAxisDTO {
    ConcatenationAxisDTO {
        id: 0,
        name: name.into(),
        background_color: Color::from_rgb(211, 211, 211),
        delimeter_color: Color::BLACK,
        text_size: 10.0,
        font: "Arial".into(),
        distance_between_marks: 40.0,
        direction,
    }
}

/// Puts one two-point function into the model.
fn seed_one_function(cx: &mut TestAppContext, canvas: &gpui_kit::Entity<CanvasState>) {
    cx.update_entity(canvas, |s, _| {
        let dto = CartesianSpaceDTO {
            name: "Space 1".into(),
            functions: vec![ConcatenationFunctionDTO {
                id: 0,
                name: "Function 1".into(),
                points: vec![Point::new(0.0, 0.0), Point::new(1.0, 1.0)],
                function_color: Color::BLACK,
                line_size: 4.0,
                line_type: LineType::Polynom,
            }],
            x_axis: axis("X", Direction::Bottom),
            y_axis: axis("Y", Direction::Left),
        };
        let mut service = FunctionCanvasService::new(&mut s.model);
        service.add_function(&dto);
    });
}

#[gpui_kit::test]
fn derivative_raises_degree(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    seed_one_function(cx, &canvas);
    cx.update_window(handle.into(), |_, _, cx| {
        math::apply_derivative(&canvas, (0, 0), cx);
    })
    .unwrap();
    cx.update_window(handle.into(), |_, _, cx| {
        math::apply_derivative(&canvas, (0, 0), cx);
    })
    .unwrap();

    cx.read_entity(&canvas, |s, _| {
        let function = &s.model.cartesian_spaces[0].functions[0];
        match function.transformers().last() {
            Some(Transformer::Derivative(transformer)) => {
                assert_eq!(transformer.degree, 2);
                assert_eq!(transformer.derivative_type, DerivativeType::Left);
                assert_eq!(transformer.axis, DerivativeAxis::YByX);
            }
            other => panic!("expected a derivative transformer, got {other:?}"),
        }
    });
}

#[gpui_kit::test]
fn wavelet_and_integral_modals_add_transformers(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    seed_one_function(cx, &canvas);
    let wavelet_form = cx
        .update_window(handle.into(), |_, window, cx| {
            math::open_wavelet(canvas.clone(), (0, 0), window, cx)
        })
        .unwrap();
    cx.update_window(handle.into(), |_, _, cx| {
        math::submit_wavelet(&wavelet_form, &canvas, cx).unwrap();
    })
    .unwrap();

    let integral_form = cx
        .update_window(handle.into(), |_, window, cx| {
            math::open_integral(canvas.clone(), (0, 0), window, cx)
        })
        .unwrap();
    cx.update_window(handle.into(), |_, window, cx| {
        let initial = integral_form.update(cx, |f, _| f.initial.clone());
        initial.update(cx, |i, ctx| {
            i.set_value(gpui_kit::SharedString::from("2.0"), window, ctx)
        });
    })
    .unwrap();
    cx.update_window(handle.into(), |_, _, cx| {
        math::submit_integral(&integral_form, &canvas, cx).unwrap();
    })
    .unwrap();

    cx.read_entity(&canvas, |s, _| {
        let function = &s.model.cartesian_spaces[0].functions[0];
        let kinds: Vec<_> = function
            .transformers()
            .iter()
            .map(|t| match t {
                Transformer::Wavelet(_) => "wavelet",
                Transformer::Integrator(_) => "integrator",
                _ => "other",
            })
            .collect();
        assert_eq!(kinds, ["wavelet", "integrator"]);
        match function.transformers().last() {
            Some(Transformer::Integrator(transformer)) => {
                assert_eq!(transformer.initial_value, 2.0);
            }
            other => panic!("expected an integrator transformer, got {other:?}"),
        }
    });
}

#[gpui_kit::test]
fn intersections_add_point_descriptions(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    // Two lines whose drawn pixels cross once (JFX searches the drawn
    // pixels, not the stored points; the render pipeline owns them).
    cx.update_entity(&canvas, |s, _| {
        let dto = CartesianSpaceDTO {
            name: "Space 1".into(),
            functions: vec![
                ConcatenationFunctionDTO {
                    id: 0,
                    name: "Function 1".into(),
                    points: vec![Point::new(0.0, 0.0), Point::new(1.0, 1.0)],
                    function_color: Color::BLACK,
                    line_size: 4.0,
                    line_type: LineType::Polynom,
                },
                ConcatenationFunctionDTO {
                    id: 1,
                    name: "Function 2".into(),
                    points: vec![Point::new(0.0, 1.0), Point::new(1.0, 0.0)],
                    function_color: Color::BLACK,
                    line_size: 4.0,
                    line_type: LineType::Polynom,
                },
            ],
            x_axis: axis("X", Direction::Bottom),
            y_axis: axis("Y", Direction::Left),
        };
        let mut service = FunctionCanvasService::new(&mut s.model);
        service.add_function(&dto);
    });

    let form = cx
        .update_window(handle.into(), |_, window, cx| {
            math::open_intersections(canvas.clone(), window, cx)
        })
        .unwrap();
    cx.update_window(handle.into(), |_, _, cx| {
        form.update(cx, |f, _| {
            f.checked[0] = true;
            f.checked[1] = true;
        });
    })
    .unwrap();
    cx.update_window(handle.into(), |_, _, cx| {
        assert!(math::submit_intersections(&form, &canvas, cx).is_ok());
    })
    .unwrap();

    cx.read_entity(&canvas, |s, _| {
        let descriptions = &s.model.cartesian_spaces[0].descriptions;
        assert_eq!(descriptions.len(), 1, "the two lines cross once");
        assert!(descriptions[0].text.starts_with("Point ("));
    });
}

#[gpui_kit::test]
fn intersections_need_two_functions(cx: &mut TestAppContext) {
    let (handle, canvas) = setup(cx);
    seed_one_function(cx, &canvas);
    let form = cx
        .update_window(handle.into(), |_, window, cx| {
            math::open_intersections(canvas.clone(), window, cx)
        })
        .unwrap();
    let result = cx
        .update_window(handle.into(), |_, _, cx| {
            math::submit_intersections(&form, &canvas, cx)
        })
        .unwrap();
    assert!(result.is_err(), "one function is not a pair");
}
