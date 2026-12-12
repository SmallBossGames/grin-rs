//! Canvas services (C# `Grin.Domain.Canvas.Services`).
//!
//! The C# services hold a reference to the canvas model and mutate the
//! elements handed to them directly. The Rust services borrow the model
//! mutably and locate the target elements by value equality inside the
//! model; an element that matches nothing is a no-op (the C# `First` calls
//! throw in that case, which the UI never triggers).

use super::{
    CartesianCopyDataModel, CartesianSpace, CartesianSpaceConverter, ConcatenationAxis,
    ConcatenationAxisConverter, ConcatenationCanvasModel, ConcatenationFunction,
    ConcatenationFunctionConverter, Description, DescriptionDto, UpdateAxisChangeSet,
    UpdateCartesianDataModel, UpdateFunctionData,
};
use crate::canvas::FontInfo;
use crate::transforms::{Transformer, TransformerKind};

/// Applies axis changes from the change dialog
/// (C# `AxisCanvasService`).
#[derive(Debug)]
pub struct AxisCanvasService<'a> {
    model: &'a mut ConcatenationCanvasModel,
}

impl<'a> AxisCanvasService<'a> {
    /// Creates the service for the given model.
    pub fn new(model: &'a mut ConcatenationCanvasModel) -> Self {
        AxisCanvasService { model }
    }

    /// Applies the change set to the given axis (C# `UpdateAxis`).
    pub fn update_axis(&mut self, axis: &ConcatenationAxis, change_set: &UpdateAxisChangeSet) {
        for space in &mut self.model.cartesian_spaces {
            for target in [&mut space.x_axis, &mut space.y_axis] {
                if target == axis {
                    target.name = change_set.name.clone();
                    target.direction = change_set.direction;
                    target.style_properties = change_set.style_properties.clone();
                    target.scale_properties = change_set.scale_properties;
                }
            }
        }

        self.model.report_axes_list_update();
    }
}

/// Copies, updates and deletes cartesian spaces
/// (C# `CartesianCanvasService`).
#[derive(Debug)]
pub struct CartesianCanvasService<'a> {
    model: &'a mut ConcatenationCanvasModel,
}

impl<'a> CartesianCanvasService<'a> {
    /// Creates the service for the given model.
    pub fn new(model: &'a mut ConcatenationCanvasModel) -> Self {
        CartesianCanvasService { model }
    }

    /// Copies the origin space under new names (C# `CopyCartesian`).
    pub fn copy_cartesian(&mut self, copy_data_model: &CartesianCopyDataModel) {
        let Some(index) = self
            .model
            .cartesian_spaces
            .iter()
            .position(|space| space == &copy_data_model.origin)
        else {
            return;
        };

        let mut new_cartesian = self.model.cartesian_spaces[index].clone_space();
        new_cartesian.name = copy_data_model.name.clone();
        new_cartesian.x_axis = copy_data_model.origin.x_axis.copy();
        new_cartesian.x_axis.name = copy_data_model.x_axis_name.clone();
        new_cartesian.y_axis = copy_data_model.origin.y_axis.copy();
        new_cartesian.y_axis.name = copy_data_model.y_axis_name.clone();

        self.model.cartesian_spaces.push(new_cartesian);

        self.model.report_cartesian_spaces_list_update();
        self.model.report_functions_list_update();
        self.model.report_axes_list_update();
        self.model.report_descriptions_list_update();
    }

    /// Deletes the given space (C# `DeleteCartesianSpace`).
    pub fn delete_cartesian_space(&mut self, space: &CartesianSpace) {
        self.model.cartesian_spaces.retain(|s| *s != *space);

        self.model.report_cartesian_spaces_list_update();
        self.model.report_functions_list_update();
        self.model.report_axes_list_update();
        self.model.report_descriptions_list_update();
    }

    /// Applies the new name and grid visibility to the given space
    /// (C# `UpdateCartesian`).
    pub fn update_cartesian(&mut self, data_model: &UpdateCartesianDataModel) {
        if let Some(space) = self
            .model
            .cartesian_spaces
            .iter_mut()
            .find(|space| **space == data_model.space)
        {
            space.is_show_grid = data_model.is_show_grid;
            space.name = data_model.name.clone();
        }

        self.model.report_cartesian_spaces_list_update();
    }
}

/// Adds, updates and deletes descriptions
/// (C# `DescriptionCanvasService`).
#[derive(Debug)]
pub struct DescriptionCanvasService<'a> {
    model: &'a mut ConcatenationCanvasModel,
}

impl<'a> DescriptionCanvasService<'a> {
    /// Creates the service for the given model.
    pub fn new(model: &'a mut ConcatenationCanvasModel) -> Self {
        DescriptionCanvasService { model }
    }

    /// Adds a description to the given space (C# `Add`).
    pub fn add(&mut self, space: &CartesianSpace, description_model: &DescriptionDto) {
        let description = Description::new(
            description_model.text.clone(),
            description_model.text_offset_x,
            description_model.text_offset_y,
            description_model.color,
            FontInfo::new(description_model.font.clone(), description_model.text_size),
            description_model.pointer_x,
            description_model.pointer_y,
        );

        if let Some(target) = self.model.cartesian_spaces.iter_mut().find(|s| *s == space) {
            target.descriptions.push(description);
        }

        self.report_update();
    }

    /// Updates a description and moves it to the target space when they
    /// differ (C# `Update`). The C# original compares the spaces by
    /// reference; the Rust port compares the space found by value against
    /// the target space.
    pub fn update(
        &mut self,
        description: &Description,
        target_space: &CartesianSpace,
        description_model: &DescriptionDto,
    ) {
        let current_index = self
            .model
            .cartesian_spaces
            .iter()
            .position(|s| s.descriptions.iter().any(|d| d == description));
        let target_index = self
            .model
            .cartesian_spaces
            .iter()
            .position(|s| s == target_space);

        let (Some(current_index), Some(target_index)) = (current_index, target_index) else {
            return;
        };

        {
            let descriptions = &mut self.model.cartesian_spaces[current_index].descriptions;
            if let Some(target) = descriptions.iter_mut().find(|d| **d == *description) {
                target.text_offset_x = description_model.text_offset_x;
                target.text_offset_y = description_model.text_offset_y;
                target.pointer_x = description_model.pointer_x;
                target.pointer_y = description_model.pointer_y;
                target.text = description_model.text.clone();
                target.color = description_model.color;
                target.font =
                    FontInfo::new(description_model.font.clone(), description_model.text_size);
            }
        }

        if current_index != target_index {
            let moved = self.model.cartesian_spaces[current_index]
                .descriptions
                .iter()
                .position(|d| d == description)
                .map(|index| {
                    self.model.cartesian_spaces[current_index]
                        .descriptions
                        .remove(index)
                });
            if let Some(moved) = moved {
                self.model.cartesian_spaces[target_index]
                    .descriptions
                    .push(moved);
            }
        }

        self.report_update();
    }

    /// Deletes the given description (C# `Delete`).
    pub fn delete(&mut self, description: &Description) {
        if let Some(space) = self
            .model
            .cartesian_spaces
            .iter_mut()
            .find(|s| s.descriptions.iter().any(|d| d == description))
        {
            space.descriptions.retain(|d| *d != *description);
        }

        self.report_update();
    }

    fn report_update(&mut self) {
        self.model.report_descriptions_list_update();
    }
}

/// Adds, updates, copies and deletes functions and their transformer chains
/// (C# `FunctionCanvasService`).
#[derive(Debug)]
pub struct FunctionCanvasService<'a> {
    model: &'a mut ConcatenationCanvasModel,
}

impl<'a> FunctionCanvasService<'a> {
    /// Creates the service for the given model.
    pub fn new(model: &'a mut ConcatenationCanvasModel) -> Self {
        FunctionCanvasService { model }
    }

    /// Merges a cartesian space DTO into the model: into an existing space
    /// with matching axis names, or as a new space (C# `AddFunction`).
    ///
    /// Preserved original quirk: the merged-into space is removed and
    /// re-appended, so it moves to the end of the space list.
    pub fn add_function(&mut self, cartesian_space: &crate::canvas::CartesianSpaceDTO) {
        let found = self.model.cartesian_spaces.iter().position(|s| {
            s.x_axis.name == cartesian_space.x_axis.name
                && s.y_axis.name == cartesian_space.y_axis.name
        });

        match found {
            None => {
                let axis_converter = ConcatenationAxisConverter;
                let space_converter = CartesianSpaceConverter;
                let x_axis = axis_converter.merge(&cartesian_space.x_axis);
                let y_axis = axis_converter.merge(&cartesian_space.y_axis);
                let added = space_converter.merge(cartesian_space, x_axis, y_axis);
                self.model.cartesian_spaces.push(added);
            }
            Some(index) => {
                let mut found = self.model.cartesian_spaces.remove(index);

                let function_converter = ConcatenationFunctionConverter;
                let functions: Vec<ConcatenationFunction> = cartesian_space
                    .functions
                    .iter()
                    .map(|dto| function_converter.convert(dto))
                    .collect();
                found.merge(functions);
                self.model.cartesian_spaces.push(found);
            }
        }
    }

    /// Copies a function into its space (C# `CopyFunction`).
    pub fn copy_function(
        &mut self,
        origin_function: &ConcatenationFunction,
        new_name: Option<&str>,
    ) {
        let name = new_name.unwrap_or(&origin_function.name);
        let new_function = origin_function.copy_with_name(name);

        if let Some(space) = self
            .model
            .cartesian_spaces
            .iter_mut()
            .find(|s| s.functions.iter().any(|f| f == origin_function))
        {
            space.functions.push(new_function);
        }

        self.model.report_functions_list_update();
    }

    /// Applies the new name, color, hiding, line size and line type to the
    /// given function (C# `UpdateFunction`).
    pub fn update_function(&mut self, data: &UpdateFunctionData) {
        if let Some(function) = self
            .model
            .cartesian_spaces
            .iter_mut()
            .flat_map(|space| space.functions.iter_mut())
            .find(|f| **f == data.function)
        {
            function.name = data.name.clone();
            function.function_color = data.color;
            function.is_hide = data.is_hide;
            function.line_size = data.line_size;
            function.line_type = data.line_type;
        }

        self.model.report_functions_list_update();
    }

    /// Applies the style update and replaces the transformer chain in one
    /// pass. C# `ChangeFunctionViewModel.commit` calls `updateFunction` and
    /// `updateTransformer` on the same object reference; with value identity
    /// the renamed function would no longer be found by the second call, so
    /// both land on the same found function here.
    pub fn update_function_with_transformers(
        &mut self,
        data: &UpdateFunctionData,
        transformers: Vec<Transformer>,
    ) -> Result<(), crate::transforms::TransformError> {
        let Some(function) = self
            .model
            .cartesian_spaces
            .iter_mut()
            .flat_map(|space| space.functions.iter_mut())
            .find(|f| **f == data.function)
        else {
            return Ok(());
        };
        function.name = data.name.clone();
        function.function_color = data.color;
        function.is_hide = data.is_hide;
        function.line_size = data.line_size;
        function.line_type = data.line_type;
        let result = function.update_transformers_transaction(move |_| transformers);
        self.model.report_functions_list_update();
        result
    }

    /// Replaces the transformer chain of the given function (C#
    /// `UpdateTransformer(function, transformers)`).
    pub fn update_transformers(
        &mut self,
        function: &ConcatenationFunction,
        transformers: Vec<Transformer>,
    ) -> Result<(), crate::transforms::TransformError> {
        self.update_transformers_with_operation(function, move |_| transformers)
    }

    /// Applies the operation to the transformer chain of the given function
    /// (C# `UpdateTransformer(function, operation)`).
    pub fn update_transformers_with_operation(
        &mut self,
        function: &ConcatenationFunction,
        operation: impl FnOnce(Vec<Transformer>) -> Vec<Transformer>,
    ) -> Result<(), crate::transforms::TransformError> {
        let found = self
            .model
            .cartesian_spaces
            .iter_mut()
            .flat_map(|space| space.functions.iter_mut())
            .find(|f| *f == function);

        let Some(found) = found else {
            return Ok(());
        };

        found.update_transformers_transaction(operation)?;

        self.model.report_functions_list_update();
        Ok(())
    }

    /// Adds the transformer to the end of the chain (C#
    /// `AddLastTransformer`).
    pub fn add_last_transformer(
        &mut self,
        function: &ConcatenationFunction,
        transformer: Transformer,
    ) -> Result<(), crate::transforms::TransformError> {
        self.update_transformers_with_operation(function, |mut transformers| {
            transformers.push(transformer);
            transformers
        })
    }

    /// Updates the last transformer of kind `K`, or appends a new one built
    /// from `K::default()` (C# `AddOrUpdateLastTransformer<T>`).
    pub fn add_or_update_last_transformer<K>(
        &mut self,
        function: &ConcatenationFunction,
        operation: impl FnOnce(K) -> K,
    ) -> Result<(), crate::transforms::TransformError>
    where
        K: TransformerKind,
    {
        self.update_transformers_with_operation(function, |mut transformers| {
            // C#: when the last transformer is of kind K, replace it with
            // operation(last); otherwise append operation(default).
            match transformers.pop() {
                Some(last) => match K::from_transformer(&last) {
                    Some(typed) => {
                        let replaced = operation(typed.clone()).into_transformer();
                        transformers.push(replaced);
                    }
                    None => {
                        transformers.push(last);
                        transformers.push(operation(K::default()).into_transformer());
                    }
                },
                None => {
                    transformers.push(operation(K::default()).into_transformer());
                }
            }
            transformers
        })
    }

    /// Deletes the function from every space (C# `DeleteFunction`).
    pub fn delete_function(&mut self, function: &ConcatenationFunction) {
        for space in &mut self.model.cartesian_spaces {
            space.functions.retain(|f| *f != *function);
        }

        self.model.report_functions_list_update();
    }
}
