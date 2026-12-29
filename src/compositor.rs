//! Logical scene graph and deterministic layer ordering.
//!
//! This module describes the visual hierarchy independently from Iced widgets
//! and GPU render targets. In particular, a logical group that requires
//! post-composition opacity is marked as such here; the GPU isolation itself is
//! implemented by the compositor backend, not by this metadata.

use crate::types::Rectangle;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LayerId {
    SceneRoot,
    Backdrop,
    BackdropInput,
    SheetAssemblyGroup,
    SheetSurface,
    Content,
    Header,
    Title,
    Subtitle,
    Search,
    ViewModeSwitch,
    Presentation,
    IconGrid,
    CardGrid,
    ListView,
    FolderOverlayGroup,
    FolderSurface,
    FolderContent,
    GlobalOverlayRoot,
    ContextMenu,
    DragPreview,
    Tooltip,
    Dialog,
    Notification,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PresentationMode {
    Icons,
    Cards,
    List,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerKind {
    Root,
    Group,
    Visual,
    Interaction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupComposition {
    Direct,
    OffscreenForGroupOpacity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoordinateSpace {
    Output,
    Parent,
    Local,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClipPolicy {
    None,
    ParentBounds,
    SheetContentBounds,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventPolicy {
    Ignore,
    PassThrough,
    Capture,
    Opaque,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerEffect {
    GroupOpacity,
    Blur,
    Mask,
    ColorFilter,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayerTransform {
    pub translation: [f32; 2],
    pub scale: [f32; 2],
}

impl Default for LayerTransform {
    fn default() -> Self {
        Self {
            translation: [0.0, 0.0],
            scale: [1.0, 1.0],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PropertyInheritance {
    pub visibility: bool,
    pub group_opacity: bool,
    pub transform: bool,
    pub clipping: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayerProperties {
    pub visible: bool,
    pub opacity: f32,
    pub coordinate_space: CoordinateSpace,
    pub transform: LayerTransform,
    pub bounds: Option<Rectangle>,
    /// Optional logical anchor used to resolve this layer's position.
    /// The anchor does not imply opacity, visibility, or transform inheritance.
    pub anchor: Option<LayerId>,
    pub z_index: i32,
    pub clip: ClipPolicy,
    pub event_policy: EventPolicy,
    pub effects: Vec<LayerEffect>,
}

impl LayerProperties {
    fn new(z_index: i32, coordinate_space: CoordinateSpace) -> Self {
        Self {
            visible: true,
            opacity: 1.0,
            coordinate_space,
            transform: LayerTransform::default(),
            bounds: None,
            anchor: None,
            z_index,
            clip: ClipPolicy::None,
            event_policy: EventPolicy::PassThrough,
            effects: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayerNode {
    pub id: LayerId,
    pub kind: LayerKind,
    pub composition: GroupComposition,
    pub properties: LayerProperties,
    pub inheritance: PropertyInheritance,
    pub children: Vec<LayerNode>,
}

impl LayerNode {
    fn root(children: Vec<Self>) -> Self {
        Self {
            id: LayerId::SceneRoot,
            kind: LayerKind::Root,
            composition: GroupComposition::Direct,
            properties: LayerProperties::new(0, CoordinateSpace::Output),
            inheritance: PropertyInheritance::default(),
            children,
        }
    }

    fn group(
        id: LayerId,
        z_index: i32,
        coordinate_space: CoordinateSpace,
        composition: GroupComposition,
        children: Vec<Self>,
    ) -> Self {
        Self {
            id,
            kind: LayerKind::Group,
            composition,
            properties: LayerProperties::new(z_index, coordinate_space),
            inheritance: PropertyInheritance::default(),
            children,
        }
    }

    fn leaf(
        id: LayerId,
        z_index: i32,
        coordinate_space: CoordinateSpace,
        kind: LayerKind,
    ) -> Self {
        Self {
            id,
            kind,
            composition: GroupComposition::Direct,
            properties: LayerProperties::new(z_index, coordinate_space),
            inheritance: PropertyInheritance::default(),
            children: Vec::new(),
        }
    }

    pub fn find(&self, id: LayerId) -> Option<&Self> {
        if self.id == id {
            return Some(self);
        }

        self.children.iter().find_map(|child| child.find(id))
    }

    fn find_mut(&mut self, id: LayerId) -> Option<&mut Self> {
        if self.id == id {
            return Some(self);
        }

        self.children
            .iter_mut()
            .find_map(|child| child.find_mut(id))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SceneGraph {
    root: LayerNode,
}

impl SceneGraph {
    pub fn new(mode: PresentationMode, close_on_backdrop_click: bool) -> Self {
        let mut backdrop = LayerNode::leaf(
            LayerId::Backdrop,
            0,
            CoordinateSpace::Output,
            LayerKind::Visual,
        );
        backdrop.properties.event_policy = EventPolicy::PassThrough;

        let mut backdrop_input = LayerNode::leaf(
            LayerId::BackdropInput,
            10,
            CoordinateSpace::Output,
            LayerKind::Interaction,
        );
        backdrop_input.properties.event_policy = if close_on_backdrop_click {
            EventPolicy::Capture
        } else {
            EventPolicy::Ignore
        };

        let mut sheet_surface = LayerNode::leaf(
            LayerId::SheetSurface,
            0,
            CoordinateSpace::Parent,
            LayerKind::Visual,
        );
        sheet_surface.inheritance.visibility = true;
        sheet_surface.inheritance.group_opacity = true;
        sheet_surface.inheritance.transform = true;

        let mut title = LayerNode::leaf(
            LayerId::Title,
            0,
            CoordinateSpace::Local,
            LayerKind::Visual,
        );
        let mut subtitle = LayerNode::leaf(
            LayerId::Subtitle,
            1,
            CoordinateSpace::Local,
            LayerKind::Visual,
        );
        let mut search = LayerNode::leaf(
            LayerId::Search,
            2,
            CoordinateSpace::Local,
            LayerKind::Visual,
        );
        let mut mode_switch = LayerNode::leaf(
            LayerId::ViewModeSwitch,
            3,
            CoordinateSpace::Local,
            LayerKind::Interaction,
        );
        search.properties.event_policy = EventPolicy::Opaque;
        mode_switch.properties.event_policy = EventPolicy::Opaque;

        for child in [&mut title, &mut subtitle, &mut search, &mut mode_switch] {
            child.inheritance.visibility = true;
            child.inheritance.group_opacity = true;
            child.inheritance.transform = true;
        }

        let mut header = LayerNode::group(
            LayerId::Header,
            0,
            CoordinateSpace::Parent,
            GroupComposition::Direct,
            vec![title, subtitle, search, mode_switch],
        );
        header.inheritance.visibility = true;
        header.inheritance.group_opacity = true;
        header.inheritance.transform = true;

        let mut icons = LayerNode::leaf(
            LayerId::IconGrid,
            0,
            CoordinateSpace::Local,
            LayerKind::Visual,
        );
        let mut cards = LayerNode::leaf(
            LayerId::CardGrid,
            1,
            CoordinateSpace::Local,
            LayerKind::Visual,
        );
        let mut list = LayerNode::leaf(
            LayerId::ListView,
            2,
            CoordinateSpace::Local,
            LayerKind::Visual,
        );
        icons.properties.visible = mode == PresentationMode::Icons;
        cards.properties.visible = mode == PresentationMode::Cards;
        list.properties.visible = mode == PresentationMode::List;
        for presentation in [&mut icons, &mut cards, &mut list] {
            presentation.inheritance.visibility = true;
            presentation.inheritance.group_opacity = true;
            presentation.inheritance.transform = true;
            presentation.inheritance.clipping = true;
            presentation.properties.clip = ClipPolicy::SheetContentBounds;
        }

        let mut presentation = LayerNode::group(
            LayerId::Presentation,
            1,
            CoordinateSpace::Parent,
            GroupComposition::Direct,
            vec![icons, cards, list],
        );
        presentation.inheritance.visibility = true;
        presentation.inheritance.group_opacity = true;
        presentation.inheritance.transform = true;
        presentation.inheritance.clipping = true;

        let mut content = LayerNode::group(
            LayerId::Content,
            1,
            CoordinateSpace::Parent,
            GroupComposition::Direct,
            vec![header, presentation],
        );
        content.inheritance.visibility = true;
        content.inheritance.group_opacity = true;
        content.inheritance.transform = true;

        let mut sheet_assembly = LayerNode::group(
            LayerId::SheetAssemblyGroup,
            100,
            CoordinateSpace::Output,
            GroupComposition::OffscreenForGroupOpacity,
            vec![sheet_surface, content],
        );
        sheet_assembly.properties.effects.push(LayerEffect::GroupOpacity);

        // Folder content is a sibling of the sheet group: it is anchored to
        // sheet geometry by the future compositor, but does not inherit the
        // sheet group's entry opacity or transform automatically.
        let mut folder_surface = LayerNode::leaf(
            LayerId::FolderSurface,
            0,
            CoordinateSpace::Parent,
            LayerKind::Visual,
        );
        let mut folder_content = LayerNode::leaf(
            LayerId::FolderContent,
            1,
            CoordinateSpace::Parent,
            LayerKind::Visual,
        );
        for child in [&mut folder_surface, &mut folder_content] {
            child.inheritance.visibility = true;
            child.inheritance.group_opacity = true;
            child.inheritance.transform = true;
        }
        folder_content.properties.event_policy = EventPolicy::Opaque;
        let mut folder = LayerNode::group(
            LayerId::FolderOverlayGroup,
            200,
            CoordinateSpace::Output,
            GroupComposition::Direct,
            vec![folder_surface, folder_content],
        );
        folder.properties.visible = false;
        folder.properties.anchor = Some(LayerId::SheetAssemblyGroup);

        let mut context_menu = LayerNode::leaf(
            LayerId::ContextMenu,
            0,
            CoordinateSpace::Output,
            LayerKind::Visual,
        );
        let mut drag_preview = LayerNode::leaf(
            LayerId::DragPreview,
            1,
            CoordinateSpace::Output,
            LayerKind::Visual,
        );
        let mut tooltip = LayerNode::leaf(
            LayerId::Tooltip,
            2,
            CoordinateSpace::Output,
            LayerKind::Visual,
        );
        let mut dialog = LayerNode::leaf(
            LayerId::Dialog,
            3,
            CoordinateSpace::Output,
            LayerKind::Visual,
        );
        let mut notification = LayerNode::leaf(
            LayerId::Notification,
            4,
            CoordinateSpace::Output,
            LayerKind::Visual,
        );
        for overlay in [
            &mut context_menu,
            &mut drag_preview,
            &mut tooltip,
            &mut dialog,
            &mut notification,
        ] {
            overlay.properties.visible = false;
        }

        let mut global_overlays = LayerNode::group(
            LayerId::GlobalOverlayRoot,
            300,
            CoordinateSpace::Output,
            GroupComposition::Direct,
            vec![context_menu, drag_preview, tooltip, dialog, notification],
        );
        for child in &mut global_overlays.children {
            child.inheritance.visibility = true;
            child.inheritance.group_opacity = true;
            child.inheritance.transform = true;
        }

        Self {
            root: LayerNode::root(vec![
                backdrop,
                backdrop_input,
                sheet_assembly,
                folder,
                global_overlays,
            ]),
        }
    }

    pub fn root_order(&self) -> Vec<LayerId> {
        let mut children: Vec<&LayerNode> = self.root.children.iter().collect();
        children.sort_by_key(|node| node.properties.z_index);
        children.into_iter().map(|node| node.id).collect()
    }

    pub fn layer(&self, id: LayerId) -> Option<&LayerNode> {
        self.root.find(id)
    }

    pub fn set_local_opacity(&mut self, id: LayerId, opacity: f32) {
        if let Some(layer) = self.root.find_mut(id) {
            layer.properties.opacity = opacity.clamp(0.0, 1.0);
        }
    }

    pub fn set_visibility(&mut self, id: LayerId, visible: bool) {
        if let Some(layer) = self.root.find_mut(id) {
            layer.properties.visible = visible;
        }
    }

    pub fn set_presentation_mode(&mut self, mode: PresentationMode) {
        for (id, active_mode) in [
            (LayerId::IconGrid, PresentationMode::Icons),
            (LayerId::CardGrid, PresentationMode::Cards),
            (LayerId::ListView, PresentationMode::List),
        ] {
            if let Some(layer) = self.root.find_mut(id) {
                layer.properties.visible = mode == active_mode;
            }
        }
    }

    pub fn set_backdrop_click_enabled(&mut self, enabled: bool) {
        if let Some(layer) = self.root.find_mut(LayerId::BackdropInput) {
            layer.properties.event_policy = if enabled {
                EventPolicy::Capture
            } else {
                EventPolicy::Ignore
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_order_is_explicit_and_deterministic() {
        let scene = SceneGraph::new(PresentationMode::Icons, true);

        assert_eq!(
            scene.root_order(),
            vec![
                LayerId::Backdrop,
                LayerId::BackdropInput,
                LayerId::SheetAssemblyGroup,
                LayerId::FolderOverlayGroup,
                LayerId::GlobalOverlayRoot,
            ]
        );
    }

    #[test]
    fn backdrop_is_full_output_and_independent_from_sheet_group() {
        let scene = SceneGraph::new(PresentationMode::Icons, true);
        let backdrop = scene.layer(LayerId::Backdrop).unwrap();
        let sheet = scene.layer(LayerId::SheetAssemblyGroup).unwrap();

        assert_eq!(backdrop.properties.coordinate_space, CoordinateSpace::Output);
        assert_eq!(backdrop.properties.clip, ClipPolicy::None);
        assert_eq!(backdrop.inheritance, PropertyInheritance::default());
        assert!(!sheet.children.iter().any(|child| child.id == LayerId::Backdrop));
    }

    #[test]
    fn sheet_group_declares_post_composition_isolation_requirement() {
        let scene = SceneGraph::new(PresentationMode::Icons, true);
        let sheet = scene.layer(LayerId::SheetAssemblyGroup).unwrap();

        assert_eq!(sheet.composition, GroupComposition::OffscreenForGroupOpacity);
        assert!(sheet.properties.effects.contains(&LayerEffect::GroupOpacity));
    }

    #[test]
    fn exactly_one_presentation_renderer_is_visible() {
        for (mode, expected) in [
            (PresentationMode::Icons, LayerId::IconGrid),
            (PresentationMode::Cards, LayerId::CardGrid),
            (PresentationMode::List, LayerId::ListView),
        ] {
            let scene = SceneGraph::new(mode, true);
            let visible = [LayerId::IconGrid, LayerId::CardGrid, LayerId::ListView]
                .into_iter()
                .filter(|id| scene.layer(*id).unwrap().properties.visible)
                .collect::<Vec<_>>();

            assert_eq!(visible, vec![expected]);
        }
    }

    #[test]
    fn header_is_separate_from_the_three_presentation_renderers() {
        let scene = SceneGraph::new(PresentationMode::Icons, true);
        let content = scene.layer(LayerId::Content).unwrap();
        let header = scene.layer(LayerId::Header).unwrap();
        let presentation = scene.layer(LayerId::Presentation).unwrap();

        assert_eq!(
            content.children.iter().map(|node| node.id).collect::<Vec<_>>(),
            vec![LayerId::Header, LayerId::Presentation]
        );
        assert_eq!(
            header.children.iter().map(|node| node.id).collect::<Vec<_>>(),
            vec![
                LayerId::Title,
                LayerId::Subtitle,
                LayerId::Search,
                LayerId::ViewModeSwitch,
            ]
        );
        assert_eq!(
            presentation.children.iter().map(|node| node.id).collect::<Vec<_>>(),
            vec![LayerId::IconGrid, LayerId::CardGrid, LayerId::ListView]
        );
    }

    #[test]
    fn changing_presentation_mode_updates_exactly_one_renderer() {
        let mut scene = SceneGraph::new(PresentationMode::Icons, true);

        for (mode, expected) in [
            (PresentationMode::Cards, LayerId::CardGrid),
            (PresentationMode::List, LayerId::ListView),
            (PresentationMode::Icons, LayerId::IconGrid),
        ] {
            scene.set_presentation_mode(mode);
            let visible = [LayerId::IconGrid, LayerId::CardGrid, LayerId::ListView]
                .into_iter()
                .filter(|id| scene.layer(*id).unwrap().properties.visible)
                .collect::<Vec<_>>();

            assert_eq!(visible, vec![expected]);
        }
    }

    #[test]
    fn folder_overlay_is_a_sibling_and_does_not_inherit_sheet_opacity() {
        let scene = SceneGraph::new(PresentationMode::Icons, true);
        let folder = scene.layer(LayerId::FolderOverlayGroup).unwrap();
        let sheet = scene.layer(LayerId::SheetAssemblyGroup).unwrap();

        assert!(!folder.properties.visible);
        assert_eq!(folder.properties.anchor, Some(LayerId::SheetAssemblyGroup));
        assert_eq!(folder.inheritance, PropertyInheritance::default());
        assert!(!sheet.children.iter().any(|child| child.id == LayerId::FolderOverlayGroup));
    }

    #[test]
    fn local_opacity_is_clamped_without_changing_other_layers() {
        let mut scene = SceneGraph::new(PresentationMode::Icons, true);
        scene.set_local_opacity(LayerId::Backdrop, 1.5);

        assert_eq!(scene.layer(LayerId::Backdrop).unwrap().properties.opacity, 1.0);
        assert_eq!(scene.layer(LayerId::SheetSurface).unwrap().properties.opacity, 1.0);
    }

    #[test]
    fn backdrop_input_policy_tracks_configuration() {
        let mut scene = SceneGraph::new(PresentationMode::Icons, true);
        assert_eq!(
            scene.layer(LayerId::BackdropInput).unwrap().properties.event_policy,
            EventPolicy::Capture
        );

        scene.set_backdrop_click_enabled(false);
        assert_eq!(
            scene.layer(LayerId::BackdropInput).unwrap().properties.event_policy,
            EventPolicy::Ignore
        );
    }
}
