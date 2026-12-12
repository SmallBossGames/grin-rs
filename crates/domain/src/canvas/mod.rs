//! The canvas model (C# `Grin.Domain.Canvas`): cartesian spaces, axes,
//! functions, descriptions, interaction settings and the model events.
//!
//! The C# original passes objects by reference between the UI and these
//! types. The Rust port owns its data: services locate elements by value
//! equality inside the model (see [`crate::canvas::services`]).

use crate::models::{Color, LineType, Point};
use crate::transforms::{PointsTransformer, Transformer};

pub mod project;
pub mod services;

kotlinx_enum! {
    /// The side of the canvas an axis is attached to (C# `Direction`).
    pub enum Direction {
        Left = "LEFT" ("Left"),
        Right = "RIGHT" ("Right"),
        Top = "TOP" ("Top"),
        Bottom = "BOTTOM" ("Bottom"),
    }
}

kotlinx_enum! {
    /// The scaling mode of an axis (C# `AxisScalingType`).
    pub enum AxisScalingType {
        Linear = "LINEAR" ("Linear"),
        Logarithmic = "LOGARITHMIC" ("Logarithmic"),
    }
}

kotlinx_enum! {
    /// How the distance between axis marks is measured
    /// (C# `MarksDistanceType`).
    pub enum MarksDistanceType {
        Pixel = "PIXEL" ("Pixel"),
        Value = "VALUE" ("Value"),
    }
}

/// The current interaction mode of the canvas (C# `EditMode`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum EditMode {
    /// No mode.
    #[default]
    None,
    /// View mode.
    View,
    /// Scale mode (drag selects an area).
    Scale,
    /// Edit mode.
    Edit,
    /// Windowed mode.
    Windowed,
    /// Selection mode.
    Selection,
    /// Move mode (drag translates an element).
    Move,
}

/// Which context menu is shown on the canvas (C# `ContextMenuType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ContextMenuType {
    /// The axis context menu.
    #[default]
    Axis,
    /// The main area context menu.
    Main,
    /// No context menu.
    None,
}

/// The kind of element being dragged on the canvas
/// (C# `MovedElementType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MovedElementType {
    /// A function is dragged.
    Function,
    /// A description is dragged.
    Description,
}

/// The way a function's data is provided (C# `InputWay`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InputWay {
    /// Loaded from a file.
    File,
    /// Given as an analytic expression.
    Analytic,
    /// Entered manually.
    Manual,
}

/// An existing axis direction, optionally bound to a function name
/// (C# `ExistDirection` record).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExistDirection {
    /// The axis direction.
    pub direction: Direction,
    /// The bound function name, if any.
    pub function_name: Option<String>,
}

/// A font reference for axis marks and descriptions
/// (C# `FontInfo` record).
#[derive(Debug, Clone, PartialEq)]
pub struct FontInfo {
    /// The font family.
    pub family: String,
    /// The font size.
    pub size: f64,
}

impl FontInfo {
    /// Creates a font reference.
    pub fn new(family: impl Into<String>, size: f64) -> Self {
        FontInfo {
            family: family.into(),
            size,
        }
    }
}

/// The visual style of an axis (C# `AxisStyleProperties`).
#[derive(Debug, Clone, PartialEq)]
pub struct AxisStyleProperties {
    /// The axis background color.
    pub background_color: Color,
    /// The reserved border height.
    pub border_height: f64,
    /// How the marks distance is measured.
    pub marks_distance_type: MarksDistanceType,
    /// The distance between marks.
    pub marks_distance: f64,
    /// The marks color.
    pub marks_color: Color,
    /// The marks font.
    pub marks_font: FontInfo,
    /// The visibility flag.
    ///
    /// Preserved original quirk: the flag is inverted — axes are drawn when
    /// `IsVisible == false`, and the C# default is `false`.
    pub is_visible: bool,
}

impl Default for AxisStyleProperties {
    /// The original defaults, including the inverted `IsVisible` quirk.
    fn default() -> Self {
        AxisStyleProperties {
            background_color: Color::TRANSPARENT,
            border_height: 60.0,
            marks_distance_type: MarksDistanceType::Pixel,
            marks_distance: 20.0,
            marks_color: Color::BLACK,
            marks_font: FontInfo::new("Arial", 12.0),
            is_visible: false,
        }
    }
}

impl AxisStyleProperties {
    /// Creates the style with the original defaults.
    pub fn new() -> Self {
        Self::default()
    }
}

/// The scaling of an axis (C# `AxisScaleProperties` record with defaults).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AxisScaleProperties {
    /// The scaling mode.
    pub scaling_type: AxisScalingType,
    /// The base of the logarithmic scaling.
    pub scaling_log_base: f64,
    /// The minimal visible value.
    pub min_value: f64,
    /// The maximal visible value.
    pub max_value: f64,
}

impl Default for AxisScaleProperties {
    fn default() -> Self {
        AxisScaleProperties {
            scaling_type: AxisScalingType::Linear,
            scaling_log_base: 10.0,
            min_value: 0.0,
            max_value: 10.0,
        }
    }
}

impl AxisScaleProperties {
    /// Creates the scaling with the original defaults.
    pub fn new() -> Self {
        Self::default()
    }
}

/// An axis of a cartesian space (C# `ConcatenationAxis`).
#[derive(Debug, Clone, PartialEq)]
pub struct ConcatenationAxis {
    /// The axis name.
    pub name: String,
    /// The side of the canvas the axis is attached to.
    pub direction: Direction,
    /// The visual style.
    pub style_properties: AxisStyleProperties,
    /// The scaling.
    pub scale_properties: AxisScaleProperties,
}

impl ConcatenationAxis {
    /// Creates an axis with the default style and scaling.
    pub fn new(name: impl Into<String>, direction: Direction) -> Self {
        ConcatenationAxis {
            name: name.into(),
            direction,
            style_properties: AxisStyleProperties::default(),
            scale_properties: AxisScaleProperties::default(),
        }
    }

    /// Creates an axis with explicit style and scaling.
    pub fn new_with_properties(
        name: impl Into<String>,
        direction: Direction,
        style_properties: AxisStyleProperties,
        scale_properties: AxisScaleProperties,
    ) -> Self {
        ConcatenationAxis {
            name: name.into(),
            direction,
            style_properties,
            scale_properties,
        }
    }

    /// Creates a copy of the axis (C# `Copy`).
    ///
    /// The C# original shares the style and scale objects between the copy
    /// and the origin; since neither is ever mutated in place through a
    /// reference, deep cloning is behaviorally equivalent.
    pub fn copy(&self) -> Self {
        self.clone()
    }
}

/// The cached state of a function's transformer chain
/// (C# `PointsCache` record).
#[derive(Debug, Clone, PartialEq)]
pub struct PointsCache {
    /// The applied transformer chain.
    pub transformers: Vec<Transformer>,
    /// The transformed x points.
    pub transformed_points_x: Vec<f64>,
    /// The transformed y points.
    pub transformed_points_y: Vec<f64>,
}

/// A function (data series) drawn in a cartesian space
/// (C# `ConcatenationFunction`).
#[derive(Debug, Clone)]
pub struct ConcatenationFunction {
    /// The function name.
    pub name: String,
    x_points: Vec<f64>,
    y_points: Vec<f64>,
    /// Whether the function is hidden.
    pub is_hide: bool,
    /// The curve color.
    pub function_color: Color,
    /// The line width.
    pub line_size: f64,
    /// The rendering style.
    pub line_type: LineType,
    /// The pixel coordinates computed by the canvas for hit testing.
    pub pixels_to_draw: Option<(Vec<f64>, Vec<f64>)>,
    cache: PointsCache,
}

impl PartialEq for ConcatenationFunction {
    /// Value identity like the C# class reference: `pixels_to_draw` is a
    /// render cache the canvas recomputes every frame, so two otherwise equal
    /// functions differ in it after any draw and must still compare equal.
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
            && self.x_points == other.x_points
            && self.y_points == other.y_points
            && self.is_hide == other.is_hide
            && self.function_color == other.function_color
            && self.line_size == other.line_size
            && self.line_type == other.line_type
            && self.cache == other.cache
    }
}

impl ConcatenationFunction {
    /// Creates a function. The C# constructor defaults `isHide` to false;
    /// the Rust port takes it explicitly.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        name: impl Into<String>,
        x_points: Vec<f64>,
        y_points: Vec<f64>,
        function_color: Color,
        line_size: f64,
        line_type: LineType,
        is_hide: bool,
    ) -> Self {
        let cache = PointsCache {
            transformers: Vec::new(),
            transformed_points_x: x_points.clone(),
            transformed_points_y: y_points.clone(),
        };
        ConcatenationFunction {
            name: name.into(),
            x_points,
            y_points,
            is_hide,
            function_color,
            line_size,
            line_type,
            pixels_to_draw: None,
            cache,
        }
    }

    /// The raw x points (C# `XPoints`).
    pub fn x_points(&self) -> &[f64] {
        &self.x_points
    }

    /// The raw y points (C# `YPoints`).
    pub fn y_points(&self) -> &[f64] {
        &self.y_points
    }

    /// The points after applying the transformer chain
    /// (C# `TransformedPoints`).
    pub fn transformed_points(&self) -> (Vec<f64>, Vec<f64>) {
        (
            self.cache.transformed_points_x.clone(),
            self.cache.transformed_points_y.clone(),
        )
    }

    /// The currently applied transformer chain (C# `Transformers`).
    pub fn transformers(&self) -> &[Transformer] {
        &self.cache.transformers
    }

    /// Applies the operation to the transformer chain and recomputes the
    /// transformed points (C# `UpdateTransformersTransaction`).
    ///
    /// As in the C# original, a failing transform leaves the previous cache
    /// untouched.
    pub fn update_transformers_transaction(
        &mut self,
        operation: impl FnOnce(Vec<Transformer>) -> Vec<Transformer>,
    ) -> Result<(), crate::transforms::TransformError> {
        let old_transformers = std::mem::take(&mut self.cache.transformers);
        let new_transformers = operation(old_transformers.clone());

        let mut x_points = self.x_points.clone();
        let mut y_points = self.y_points.clone();
        for transformer in &new_transformers {
            match transformer.transform(x_points, y_points) {
                Ok((next_x, next_y)) => {
                    x_points = next_x;
                    y_points = next_y;
                }
                Err(error) => {
                    self.cache.transformers = old_transformers;
                    return Err(error);
                }
            }
        }

        self.cache = PointsCache {
            transformers: new_transformers,
            transformed_points_x: x_points,
            transformed_points_y: y_points,
        };
        Ok(())
    }

    /// Creates a copy of the function sharing the transformer cache values
    /// (C# `Copy`). The C# `Copy` also allows overriding every field; the
    /// application only overrides the name, which
    /// [`ConcatenationFunction::copy_with_name`] covers.
    pub fn copy(&self) -> Self {
        self.clone()
    }

    /// Creates a copy of the function with a new name (C# `Copy(name: ...)`).
    pub fn copy_with_name(&self, name: impl Into<String>) -> Self {
        let mut copy = self.copy();
        copy.name = name.into();
        copy
    }

    /// Checks whether any pixel of the series is near the given point
    /// (C# `IsPixelsNearBy`).
    pub fn is_pixels_near_by(x_pixels: &[f64], y_pixels: &[f64], x: f64, y: f64) -> bool {
        x_pixels
            .iter()
            .zip(y_pixels.iter())
            .any(|(px, py)| Point::is_near_by(x, y, *px, *py))
    }

    /// Returns the index of the first pixel near the given point, or -1
    /// (C# `IndexOfPixelsNearBy`).
    pub fn index_of_pixels_near_by(x_pixels: &[f64], y_pixels: &[f64], x: f64, y: f64) -> i64 {
        for (index, (px, py)) in x_pixels.iter().zip(y_pixels.iter()).enumerate() {
            if Point::is_near_by(x, y, *px, *py) {
                return index as i64;
            }
        }
        -1
    }
}

/// A text annotation attached to a cartesian space
/// (C# `Description`).
#[derive(Debug, Clone, PartialEq)]
pub struct Description {
    /// The annotation text.
    pub text: String,
    /// The text x offset.
    pub text_offset_x: f64,
    /// The text y offset.
    pub text_offset_y: f64,
    /// The text color.
    pub color: Color,
    /// The text font.
    pub font: FontInfo,
    /// The pointer x position.
    pub pointer_x: f64,
    /// The pointer y position.
    pub pointer_y: f64,
}

impl Description {
    /// Creates a description.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        text: impl Into<String>,
        text_offset_x: f64,
        text_offset_y: f64,
        color: Color,
        font: FontInfo,
        pointer_x: f64,
        pointer_y: f64,
    ) -> Self {
        Description {
            text: text.into(),
            text_offset_x,
            text_offset_y,
            color,
            font,
            pointer_x,
            pointer_y,
        }
    }

    /// Checks whether the point is within the description's hit area
    /// (C# `IsLocated`).
    pub fn is_located(&self, event_x: f64, event_y: f64) -> bool {
        self.text_offset_x - self.font.size * 2.0 < event_x
            && event_x < self.text_offset_x + self.font.size * 2.0
            && self.text_offset_y - self.font.size * 2.0 < event_y
            && event_y < self.text_offset_y + self.font.size * 2.0
    }
}

/// A cartesian space: a named plot area with functions, descriptions and
/// two axes (C# `CartesianSpace`).
#[derive(Debug, Clone, PartialEq)]
pub struct CartesianSpace {
    /// The space name.
    pub name: String,
    /// The functions drawn in the space.
    pub functions: Vec<ConcatenationFunction>,
    /// The descriptions attached to the space.
    pub descriptions: Vec<Description>,
    /// The x axis.
    pub x_axis: ConcatenationAxis,
    /// The y axis.
    pub y_axis: ConcatenationAxis,
    /// Whether the grid is shown.
    pub is_show_grid: bool,
}

impl CartesianSpace {
    /// Creates a space; the C# constructor defaults `isShowGrid` to false.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        name: impl Into<String>,
        functions: Vec<ConcatenationFunction>,
        descriptions: Vec<Description>,
        x_axis: ConcatenationAxis,
        y_axis: ConcatenationAxis,
    ) -> Self {
        CartesianSpace {
            name: name.into(),
            functions,
            descriptions,
            x_axis,
            y_axis,
            is_show_grid: false,
        }
    }

    /// The two axes of the space (C# `Axes`).
    pub fn axes(&self) -> [&ConcatenationAxis; 2] {
        [&self.x_axis, &self.y_axis]
    }

    /// Creates a deep copy of the space (functions and axes are copied;
    /// descriptions are copied as values — the C# original shares the
    /// description objects between the copy and the origin).
    pub fn clone_space(&self) -> Self {
        self.clone()
    }

    /// Appends the given functions to the space (C# `Merge`).
    pub fn merge(&mut self, in_functions: impl IntoIterator<Item = ConcatenationFunction>) {
        self.functions.extend(in_functions);
    }
}

/// Transfer object describing an axis to be merged into the canvas
/// (C# `ConcatenationAxisDTO`).
#[derive(Debug, Clone, PartialEq)]
pub struct ConcatenationAxisDTO {
    /// The original identifier (a Guid in C#).
    pub id: u128,
    /// The axis name.
    pub name: String,
    /// The axis background color.
    pub background_color: Color,
    /// The marks color (the C# property is spelled `DelimeterColor`).
    pub delimeter_color: Color,
    /// The marks font size.
    pub text_size: f64,
    /// The marks font family.
    pub font: String,
    /// The distance between marks.
    pub distance_between_marks: f64,
    /// The axis direction.
    pub direction: Direction,
}

/// Transfer object describing a function to be merged into the canvas
/// (C# `ConcatenationFunctionDTO`).
#[derive(Debug, Clone, PartialEq)]
pub struct ConcatenationFunctionDTO {
    /// The original identifier (a Guid in C#).
    pub id: u128,
    /// The function name.
    pub name: String,
    /// The function points.
    pub points: Vec<Point>,
    /// The curve color.
    pub function_color: Color,
    /// The line width.
    pub line_size: f64,
    /// The rendering style.
    pub line_type: LineType,
}

/// Transfer object describing a cartesian space to be merged into the canvas
/// (C# `CartesianSpaceDTO`).
#[derive(Debug, Clone, PartialEq)]
pub struct CartesianSpaceDTO {
    /// The space name.
    pub name: String,
    /// The functions to merge.
    pub functions: Vec<ConcatenationFunctionDTO>,
    /// The x axis description.
    pub x_axis: ConcatenationAxisDTO,
    /// The y axis description.
    pub y_axis: ConcatenationAxisDTO,
}

/// Converts function transfer objects into function models
/// (C# `ConcatenationFunctionConverter`).
#[derive(Debug, Clone, Copy, Default)]
pub struct ConcatenationFunctionConverter;

impl ConcatenationFunctionConverter {
    /// Converts the DTO into a function model (hidden state defaults to
    /// false, as in the C# converter).
    pub fn convert(&self, source: &ConcatenationFunctionDTO) -> ConcatenationFunction {
        ConcatenationFunction::new(
            source.name.clone(),
            source.points.iter().map(|p| p.x).collect(),
            source.points.iter().map(|p| p.y).collect(),
            source.function_color,
            source.line_size,
            source.line_type,
            false,
        )
    }
}

/// Converts axis transfer objects into axis models
/// (C# `ConcatenationAxisConverter`).
#[derive(Debug, Clone, Copy, Default)]
pub struct ConcatenationAxisConverter;

impl ConcatenationAxisConverter {
    /// Converts the DTO into an axis model. The remaining style properties
    /// keep their defaults, as in the C# converter.
    pub fn merge(&self, source: &ConcatenationAxisDTO) -> ConcatenationAxis {
        ConcatenationAxis::new_with_properties(
            source.name.clone(),
            source.direction,
            AxisStyleProperties {
                background_color: source.background_color,
                marks_distance: source.distance_between_marks,
                marks_font: FontInfo::new(source.font.clone(), source.text_size),
                marks_color: source.delimeter_color,
                ..AxisStyleProperties::default()
            },
            AxisScaleProperties::default(),
        )
    }
}

/// Converts cartesian space transfer objects into space models
/// (C# `CartesianSpaceConverter`).
#[derive(Debug, Clone, Copy, Default)]
pub struct CartesianSpaceConverter;

impl CartesianSpaceConverter {
    /// Converts the DTO together with the given axes into a space model
    /// (descriptions start empty, the grid is hidden, as in the C#
    /// converter).
    pub fn merge(
        &self,
        source: &CartesianSpaceDTO,
        x_axis: ConcatenationAxis,
        y_axis: ConcatenationAxis,
    ) -> CartesianSpace {
        let converter = ConcatenationFunctionConverter;
        CartesianSpace::new(
            source.name.clone(),
            source
                .functions
                .iter()
                .map(|dto| converter.convert(dto))
                .collect(),
            Vec::new(),
            x_axis,
            y_axis,
        )
    }
}

/// The new state of an axis from a change dialog
/// (C# `UpdateAxisChangeSet` record).
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateAxisChangeSet {
    /// The new axis name.
    pub name: String,
    /// The new axis direction.
    pub direction: Direction,
    /// The new style properties.
    pub style_properties: AxisStyleProperties,
    /// The new scale properties.
    pub scale_properties: AxisScaleProperties,
}

/// The new state of a cartesian space from a change dialog
/// (C# `UpdateCartesianDataModel` record). The `space` field identifies the
/// target space by value.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateCartesianDataModel {
    /// The space to update (value identity).
    pub space: CartesianSpace,
    /// The new space name.
    pub name: String,
    /// Whether the grid is shown.
    pub is_show_grid: bool,
}

/// The data for copying a cartesian space
/// (C# `CartesianCopyDataModel` record). The `origin` field identifies the
/// source space by value.
#[derive(Debug, Clone, PartialEq)]
pub struct CartesianCopyDataModel {
    /// The space to copy (value identity).
    pub origin: CartesianSpace,
    /// The new space name.
    pub name: String,
    /// The new x axis name.
    pub x_axis_name: String,
    /// The new y axis name.
    pub y_axis_name: String,
}

/// The new state of a function from a change dialog
/// (C# `UpdateFunctionData` record). The `function` field identifies the
/// target function by value.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdateFunctionData {
    /// The function to update (value identity).
    pub function: ConcatenationFunction,
    /// The new function name.
    pub name: String,
    /// The new curve color.
    pub color: Color,
    /// The new line width.
    pub line_size: f64,
    /// The new rendering style.
    pub line_type: LineType,
    /// Whether the function is hidden.
    pub is_hide: bool,
}

/// The data for creating or updating a description
/// (C# `DescriptionDto` record). The C# original holds the target space by
/// reference; the Rust services take the target space as a value-identified
/// parameter instead.
#[derive(Debug, Clone, PartialEq)]
pub struct DescriptionDto {
    /// The text x offset.
    pub text_offset_x: f64,
    /// The text y offset.
    pub text_offset_y: f64,
    /// The pointer x position.
    pub pointer_x: f64,
    /// The pointer y position.
    pub pointer_y: f64,
    /// The annotation text.
    pub text: String,
    /// The text font size.
    pub text_size: f64,
    /// The text color.
    pub color: Color,
    /// The text font family.
    pub font: String,
}

/// Tracks the last pointer position while an element is being dragged
/// (C# `DraggedSettings`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DraggedSettings {
    /// The last pointer x.
    pub last_x: f64,
    /// The last pointer y.
    pub last_y: f64,
}

impl Default for DraggedSettings {
    fn default() -> Self {
        // The C# original initializes both to -1.0.
        DraggedSettings {
            last_x: -1.0,
            last_y: -1.0,
        }
    }
}

/// The state of a rectangle selection on the canvas
/// (C# `SelectionSettings`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SelectionSettings {
    /// Whether the first point is selected.
    pub is_first_point_selected: bool,
    /// Whether the second point is selected.
    pub is_second_point_selected: bool,
    /// The first corner.
    pub first_point: Point,
    /// The second corner.
    pub second_point: Point,
}

impl Default for SelectionSettings {
    fn default() -> Self {
        SelectionSettings {
            is_first_point_selected: false,
            is_second_point_selected: false,
            first_point: Point::ZERO,
            second_point: Point::ZERO,
        }
    }
}

impl SelectionSettings {
    /// Clears the selection (C# `Reset`).
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// The selected area; 0.0 while not both points are selected
    /// (C# `Area`).
    pub fn area(&self) -> f64 {
        if self.is_first_point_selected && self.is_second_point_selected {
            (self.max_y() - self.min_y()) * (self.max_x() - self.min_x())
        } else {
            0.0
        }
    }

    /// The minimal x of the selection (C# `MinX`).
    pub fn min_x(&self) -> f64 {
        self.first_point.x.min(self.second_point.x)
    }

    /// The maximal x of the selection (C# `MaxX`).
    pub fn max_x(&self) -> f64 {
        self.first_point.x.max(self.second_point.x)
    }

    /// The minimal y of the selection (C# `MinY`).
    pub fn min_y(&self) -> f64 {
        self.first_point.y.min(self.second_point.y)
    }

    /// The maximal y of the selection (C# `MaxY`).
    pub fn max_y(&self) -> f64 {
        self.first_point.y.max(self.second_point.y)
    }
}

/// Move state for a function (in axis units)
/// (C# `FunctionMoveSettings`).
#[derive(Debug, Clone, PartialEq)]
pub struct FunctionMoveSettings {
    /// The current x in axis units.
    pub current_x: f64,
    /// The current y in axis units.
    pub current_y: f64,
    /// The moved function (value copy; the C# original holds a reference).
    pub function: ConcatenationFunction,
    /// The space index of the moved function (the Rust replacement for the
    /// C# reference; valid while the press that created the settings lives).
    pub space_ix: usize,
    /// The function index within the space.
    pub function_ix: usize,
    /// The space's x axis.
    pub x_axis: ConcatenationAxis,
    /// The space's y axis.
    pub y_axis: ConcatenationAxis,
}

/// Move state for a description (in pixels)
/// (C# `DescriptionMoveSettings`).
#[derive(Debug, Clone, PartialEq)]
pub struct DescriptionMoveSettings {
    /// The current x in pixels.
    pub current_x: f64,
    /// The current y in pixels.
    pub current_y: f64,
    /// The moved description (value copy).
    pub description: Description,
    /// The space index of the moved description (the Rust replacement for
    /// the C# reference; valid while the press lives).
    pub space_ix: usize,
    /// The description index within the space.
    pub description_ix: usize,
}

/// The state of an element being moved on the canvas
/// (C# `IMoveSettings` hierarchy).
// The function variant carries the moved function and both axes; boxing it
// would complicate the API for a transient UI state holder.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq)]
pub enum MoveSettings {
    /// A function is moved.
    Function(FunctionMoveSettings),
    /// A description is moved.
    Description(DescriptionMoveSettings),
}

impl MoveSettings {
    /// The current x (C# `IMoveSettings.CurrentX`).
    pub fn current_x(&self) -> f64 {
        match self {
            MoveSettings::Function(s) => s.current_x,
            MoveSettings::Description(s) => s.current_x,
        }
    }

    /// The current y (C# `IMoveSettings.CurrentY`).
    pub fn current_y(&self) -> f64 {
        match self {
            MoveSettings::Function(s) => s.current_y,
            MoveSettings::Description(s) => s.current_y,
        }
    }
}

/// The state of a trace (hover) on a function
/// (C# `TraceSettings`).
#[derive(Debug, Clone, PartialEq)]
pub struct TraceSettings {
    /// The pressed point.
    pub pressed_point: Point,
    /// The space's x axis.
    pub x_axis: ConcatenationAxis,
    /// The space's y axis.
    pub y_axis: ConcatenationAxis,
}

impl TraceSettings {
    /// Creates the trace state.
    pub fn new(pressed_point: Point, x_axis: ConcatenationAxis, y_axis: ConcatenationAxis) -> Self {
        TraceSettings {
            pressed_point,
            x_axis,
            y_axis,
        }
    }
}

/// The reserved space of the canvas sides (C# `Offsets`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Offsets {
    /// The reserved top space.
    pub top: f64,
    /// The reserved right space.
    pub right: f64,
    /// The reserved bottom space.
    pub bottom: f64,
    /// The reserved left space.
    pub left: f64,
}

impl Offsets {
    /// Increases the reserved space of the given direction by the given
    /// height (C# `Increase`).
    pub fn increase(&mut self, height: f64, direction: Direction) {
        match direction {
            Direction::Left => self.left += height,
            Direction::Right => self.right += height,
            Direction::Top => self.top += height,
            Direction::Bottom => self.bottom += height,
        }
    }

    /// The reserved space of the given direction (C# `GetByDirection`).
    pub fn get_by_direction(&self, direction: Direction) -> f64 {
        match direction {
            Direction::Left => self.left,
            Direction::Right => self.right,
            Direction::Top => self.top,
            Direction::Bottom => self.bottom,
        }
    }
}

/// The initial data for a canvas (C# `InitCanvasData` record).
#[derive(Debug, Clone, PartialEq)]
pub struct InitCanvasData {
    /// The cartesian spaces to display.
    pub cartesian_spaces: Vec<CartesianSpace>,
}

/// The initial data of a description modal window
/// (C# `IDescriptionModalInitData` hierarchy).
#[derive(Debug, Clone, PartialEq)]
pub enum DescriptionModalInitData {
    /// Initial data for creating a new description.
    Create(DescriptionModalForCreate),
    /// Initial data for updating an existing description.
    Update(DescriptionModalForUpdate),
}

/// Initial data for creating a new description
/// (C# `DescriptionModalForCreate`).
#[derive(Debug, Clone, PartialEq)]
pub struct DescriptionModalForCreate {
    /// The target space (value copy).
    pub cartesian_space: CartesianSpace,
    /// The x position.
    pub x_position: f64,
    /// The y position.
    pub y_position: f64,
}

/// Initial data for updating an existing description
/// (C# `DescriptionModalForUpdate`).
#[derive(Debug, Clone, PartialEq)]
pub struct DescriptionModalForUpdate {
    /// The target space (value copy).
    pub cartesian_space: CartesianSpace,
    /// The description to update (value copy).
    pub description: Description,
}

type FunctionsListener = Box<dyn FnMut(&[ConcatenationFunction])>;
type AxesListener = Box<dyn FnMut(&[ConcatenationAxis])>;
type SpacesListener = Box<dyn FnMut(&[CartesianSpace])>;
type DescriptionsListener = Box<dyn FnMut(&[Description])>;

/// The state of the canvas: all cartesian spaces and the events raised when
/// their contents change (C# `ConcatenationCanvasModel`).
///
/// The C# original uses events; the Rust port keeps listener callbacks.
pub struct ConcatenationCanvasModel {
    /// All cartesian spaces (C# `CartesianSpaces`).
    pub cartesian_spaces: Vec<CartesianSpace>,
    functions_listeners: Vec<FunctionsListener>,
    axes_listeners: Vec<AxesListener>,
    cartesian_spaces_listeners: Vec<SpacesListener>,
    descriptions_listeners: Vec<DescriptionsListener>,
}

impl Clone for ConcatenationCanvasModel {
    fn clone(&self) -> Self {
        // Listeners are not carried over: the C# model's events stay
        // attached to the original instance.
        ConcatenationCanvasModel {
            cartesian_spaces: self.cartesian_spaces.clone(),
            functions_listeners: Vec::new(),
            axes_listeners: Vec::new(),
            cartesian_spaces_listeners: Vec::new(),
            descriptions_listeners: Vec::new(),
        }
    }
}

impl PartialEq for ConcatenationCanvasModel {
    fn eq(&self, other: &Self) -> bool {
        self.cartesian_spaces == other.cartesian_spaces
    }
}

impl std::fmt::Debug for ConcatenationCanvasModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConcatenationCanvasModel")
            .field("cartesian_spaces", &self.cartesian_spaces)
            .finish_non_exhaustive()
    }
}

impl Default for ConcatenationCanvasModel {
    fn default() -> Self {
        Self::new()
    }
}

impl ConcatenationCanvasModel {
    /// Creates an empty model.
    pub fn new() -> Self {
        ConcatenationCanvasModel {
            cartesian_spaces: Vec::new(),
            functions_listeners: Vec::new(),
            axes_listeners: Vec::new(),
            cartesian_spaces_listeners: Vec::new(),
            descriptions_listeners: Vec::new(),
        }
    }

    /// All functions of all spaces (C# `Functions`).
    pub fn functions(&self) -> Vec<ConcatenationFunction> {
        self.cartesian_spaces
            .iter()
            .flat_map(|space| space.functions.iter().cloned())
            .collect()
    }

    /// All axes of all spaces (C# `Axes`).
    pub fn axes(&self) -> Vec<ConcatenationAxis> {
        self.cartesian_spaces
            .iter()
            .flat_map(|space| space.axes().into_iter().cloned())
            .collect()
    }

    /// All descriptions of all spaces (C# `Descriptions`).
    pub fn descriptions(&self) -> Vec<Description> {
        self.cartesian_spaces
            .iter()
            .flat_map(|space| space.descriptions.iter().cloned())
            .collect()
    }

    /// Expands each space's axis min/max to the data bounds plus a 1% indent
    /// (JFX `ConcatenationCanvasController.normalizeSpaces`).
    pub fn normalize_spaces(&mut self) {
        const DEFAULT_INDENT: f64 = 0.01;
        for space in &mut self.cartesian_spaces {
            let mut min_x = f64::INFINITY;
            let mut max_x = f64::NEG_INFINITY;
            let mut min_y = f64::INFINITY;
            let mut max_y = f64::NEG_INFINITY;
            for function in &space.functions {
                let (x_points, y_points) = function.transformed_points();
                for x in x_points {
                    min_x = min_x.min(x);
                    max_x = max_x.max(x);
                }
                for y in y_points {
                    min_y = min_y.min(y);
                    max_y = max_y.max(y);
                }
            }
            // A space without functions has no data bounds; the original would
            // set infinite axis bounds, so leave the space untouched.
            if !min_x.is_finite() || !min_y.is_finite() {
                continue;
            }
            let indent_x = (max_x - min_x) * DEFAULT_INDENT;
            let indent_y = (max_y - min_y) * DEFAULT_INDENT;
            space.x_axis.scale_properties.min_value = min_x - indent_x;
            space.x_axis.scale_properties.max_value = max_x + indent_x;
            space.y_axis.scale_properties.min_value = min_y - indent_y;
            space.y_axis.scale_properties.max_value = max_y + indent_y;
        }
    }

    /// Subscribes to function list updates (C# `FunctionsListUpdated`).
    pub fn add_functions_listener(
        &mut self,
        listener: impl FnMut(&[ConcatenationFunction]) + 'static,
    ) {
        self.functions_listeners.push(Box::new(listener));
    }

    /// Subscribes to axis list updates (C# `AxesListUpdated`).
    pub fn add_axes_listener(&mut self, listener: impl FnMut(&[ConcatenationAxis]) + 'static) {
        self.axes_listeners.push(Box::new(listener));
    }

    /// Subscribes to cartesian space list updates
    /// (C# `CartesianSpacesListUpdated`).
    pub fn add_cartesian_spaces_listener(
        &mut self,
        listener: impl FnMut(&[CartesianSpace]) + 'static,
    ) {
        self.cartesian_spaces_listeners.push(Box::new(listener));
    }

    /// Subscribes to description list updates
    /// (C# `DescriptionsListUpdated`).
    pub fn add_descriptions_listener(&mut self, listener: impl FnMut(&[Description]) + 'static) {
        self.descriptions_listeners.push(Box::new(listener));
    }

    /// Raises the functions list update event (C#
    /// `ReportFunctionsListUpdate`).
    pub fn report_functions_list_update(&mut self) {
        let functions = self.functions();
        for listener in &mut self.functions_listeners {
            listener(&functions);
        }
    }

    /// Raises the axes list update event (C# `ReportAxesListUpdate`).
    pub fn report_axes_list_update(&mut self) {
        let axes = self.axes();
        for listener in &mut self.axes_listeners {
            listener(&axes);
        }
    }

    /// Raises the cartesian spaces list update event
    /// (C# `ReportCartesianSpacesListUpdate`).
    pub fn report_cartesian_spaces_list_update(&mut self) {
        let spaces = self.cartesian_spaces.clone();
        for listener in &mut self.cartesian_spaces_listeners {
            listener(&spaces);
        }
    }

    /// Raises the descriptions list update event
    /// (C# `ReportDescriptionsListUpdate`).
    pub fn report_descriptions_list_update(&mut self) {
        let descriptions = self.descriptions();
        for listener in &mut self.descriptions_listeners {
            listener(&descriptions);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_spaces_expands_axes_to_data_bounds_plus_indent() {
        let mut model = ConcatenationCanvasModel::default();
        let function = ConcatenationFunction::new(
            "f(x)",
            vec![0.0, 10.0],
            vec![-5.0, 5.0],
            Color::RED,
            2.0,
            LineType::Polynom,
            false,
        );
        model.cartesian_spaces.push(CartesianSpace::new(
            "Space 1",
            vec![function],
            vec![],
            ConcatenationAxis::new("x", Direction::Bottom),
            ConcatenationAxis::new("y", Direction::Left),
        ));

        model.normalize_spaces();

        let space = &model.cartesian_spaces[0];
        // Data bounds [0, 10] × [-5, 5] plus the 1% indent.
        assert!((space.x_axis.scale_properties.min_value + 0.1).abs() < 1e-9);
        assert!((space.x_axis.scale_properties.max_value - 10.1).abs() < 1e-9);
        assert!((space.y_axis.scale_properties.min_value + 5.1).abs() < 1e-9);
        assert!((space.y_axis.scale_properties.max_value - 5.1).abs() < 1e-9);
    }

    #[test]
    fn normalize_spaces_leaves_functionless_space_untouched() {
        let mut model = ConcatenationCanvasModel::default();
        model.cartesian_spaces.push(CartesianSpace::new(
            "Space 1",
            vec![],
            vec![],
            ConcatenationAxis::new("x", Direction::Bottom),
            ConcatenationAxis::new("y", Direction::Left),
        ));
        let before = model.cartesian_spaces[0].x_axis.scale_properties;

        model.normalize_spaces();

        let after = model.cartesian_spaces[0].x_axis.scale_properties;
        assert_eq!(after.min_value, before.min_value);
        assert_eq!(after.max_value, before.max_value);
    }
}
