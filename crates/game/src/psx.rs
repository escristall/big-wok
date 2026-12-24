//! The renderer's two materials: one for things in the kitchen, one for the finished picture.

use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    camera::{RenderTarget, visibility::RenderLayers},
    core_pipeline::tonemapping::Tonemapping,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    reflect::TypePath,
    render::render_resource::{
        AsBindGroup, Extent3d, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
        TextureDimension, TextureFormat,
    },
    shader::ShaderRef,
    sprite_render::{Material2d, Material2dPlugin},
};

/// The size at which the kitchen is drawn, whatever the size of the window.
pub const SMALL: UVec2 = UVec2::new(640, 360);
/// Vertices snap to a grid coarser than the pixels, or the wobble could not be seen.
const GRID: Vec2 = Vec2::new(400.0, 225.0);
pub const LAMPS: usize = 6;
const SCREEN_LAYER: usize = 1;

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct Look {
    pub tint: Vec4,
    pub style: Vec4,
    pub motion: Vec4,
    pub ambient: Vec4,
    pub lamp_at: [Vec4; LAMPS],
    pub lamp_color: [Vec4; LAMPS],
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Psx {
    #[uniform(0)]
    pub look: Look,
    #[texture(1)]
    #[sampler(2)]
    pub picture: Handle<Image>,
    pub blend: AlphaMode,
    pub two_sided: bool,
}

impl Psx {
    pub fn new(picture: Handle<Image>) -> Self {
        let look = Look {
            tint: Vec4::ONE,
            style: Vec4::new(0.0, 0.55, GRID.x, GRID.y),
            motion: Vec4::new(0.0, 0.0, 0.0, 0.16),
            ..default()
        };
        Self {
            look,
            picture,
            blend: AlphaMode::Opaque,
            two_sided: false,
        }
    }

    pub fn tint(mut self, color: Color) -> Self {
        self.look.tint = color.to_linear().to_vec4();
        self
    }

    /// Gives its own light: 0 not at all, 1 regardless of any lamp.
    pub fn glowing(mut self, share: f32) -> Self {
        self.look.style.x = share;
        self
    }

    pub fn blended(mut self, mode: AlphaMode) -> Self {
        self.blend = mode;
        self.two_sided = true;
        self
    }

    /// For what has to be read: no sliding, no snapping.
    pub fn steady(mut self) -> Self {
        self.look.style = Vec4::new(self.look.style.x, 0.0, 0.0, 0.0);
        self
    }

    pub fn both_sides(mut self) -> Self {
        self.two_sided = true;
        self
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct PsxKey {
    two_sided: bool,
}

impl From<&Psx> for PsxKey {
    fn from(m: &Psx) -> Self {
        Self {
            two_sided: m.two_sided,
        }
    }
}

impl Material for Psx {
    fn vertex_shader() -> ShaderRef {
        "embedded://game/shaders/psx.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://game/shaders/psx.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        self.blend
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let layout = layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_NORMAL.at_shader_location(1),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(2),
            Mesh::ATTRIBUTE_COLOR.at_shader_location(3),
        ])?;
        descriptor.vertex.buffers = vec![layout];
        // Everything is thin, close or both, so nothing is culled.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

#[derive(ShaderType, Clone, Copy, Debug, Default)]
pub struct Print {
    pub size: Vec4,
    pub craving: Vec4,
    pub print: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct Screen {
    #[uniform(0)]
    pub print: Print,
    #[texture(1)]
    #[sampler(2)]
    pub picture: Handle<Image>,
}

impl Material2d for Screen {
    fn fragment_shader() -> ShaderRef {
        "embedded://game/shaders/screen.wesl".into()
    }
}

/// The lamps, set once a frame, and copied into every material.
#[derive(Resource, Default)]
pub struct Lamps {
    pub ambient: Vec3,
    /// Position, falloff, color, and how much of it painted shade blocks.
    pub lamps: [(Vec3, f32, Vec3, f32); LAMPS],
}

/// What the finished picture goes through, set once a frame.
#[derive(Resource)]
pub struct Lens {
    pub craving: Vec4,
    /// 1 is normal, 0 is black.
    pub bright: f32,
    pub seconds: f32,
}

#[derive(Resource)]
pub struct TheScreen(pub Handle<Screen>);

/// The camera that is the cook's head.
#[derive(Component)]
pub struct Head;

/// The camera that shows the finished picture.
#[derive(Component)]
pub struct Projector;

#[derive(Component)]
struct Sheet;

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "shaders/psx.wesl");
    embedded_asset!(app, "shaders/screen.wesl");
    app.add_plugins((
        MaterialPlugin::<Psx>::default(),
        Material2dPlugin::<Screen>::default(),
    ))
    .init_resource::<Lamps>()
    .insert_resource(Lens {
        craving: Vec4::ZERO,
        bright: 1.0,
        seconds: 0.0,
    })
    .add_systems(Startup, setup)
    .add_systems(PostUpdate, (light, develop, fit));
}

pub fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut screens: ResMut<Assets<Screen>>,
) {
    let mut small =
        Image::new_target_texture(SMALL.x, SMALL.y, TextureFormat::Rgba8UnormSrgb, None);
    small.sampler = nearest(ImageAddressMode::ClampToEdge);
    let small = images.add(small);
    commands.spawn((
        Head,
        Camera3d::default(),
        Camera {
            order: -1,
            clear_color: Color::BLACK.into(),
            ..default()
        },
        RenderTarget::Image(small.clone().into()),
        Projection::Perspective(PerspectiveProjection {
            fov: 62f32.to_radians(),
            aspect_ratio: SMALL.x as f32 / SMALL.y as f32,
            near: 0.03,
            far: 40.0,
            ..default()
        }),
        Tonemapping::None,
        Msaa::Off,
        Transform::default(),
    ));
    let screen = screens.add(Screen {
        print: Print::default(),
        picture: small,
    });
    commands.insert_resource(TheScreen(screen.clone()));
    commands.spawn((
        Sheet,
        Mesh2d(meshes.add(Rectangle::new(SMALL.x as f32, SMALL.y as f32))),
        MeshMaterial2d(screen),
        RenderLayers::layer(SCREEN_LAYER),
    ));
    commands.spawn((
        Projector,
        Camera2d,
        Camera {
            clear_color: Color::BLACK.into(),
            ..default()
        },
        Tonemapping::None,
        Msaa::Off,
        RenderLayers::layer(SCREEN_LAYER),
    ));
}

/// The largest picture of the right shape that fits.
fn fit(camera: Single<&Camera, With<Projector>>, mut sheet: Single<&mut Transform, With<Sheet>>) {
    if let Some(size) = camera.logical_viewport_size() {
        let scale = (size / SMALL.as_vec2()).min_element();
        sheet.scale = Vec3::new(scale, scale, 1.0);
    }
}

fn light(lamps: Res<Lamps>, lens: Res<Lens>, mut materials: ResMut<Assets<Psx>>) {
    for (_, mut m) in materials.iter_mut() {
        let look = &mut m.look;
        look.motion.z = lens.seconds;
        look.ambient = lamps.ambient.extend(0.0);
        for (i, (at, falloff, color, shade)) in lamps.lamps.iter().enumerate() {
            look.lamp_at[i] = at.extend(*falloff);
            look.lamp_color[i] = color.extend(*shade);
        }
    }
}

fn develop(lens: Res<Lens>, screen: Res<TheScreen>, mut screens: ResMut<Assets<Screen>>) {
    if let Some(mut s) = screens.get_mut(&screen.0) {
        s.print = Print {
            size: Vec4::new(SMALL.x as f32, SMALL.y as f32, lens.seconds, lens.bright),
            craving: lens.craving,
            print: Vec4::new(23.0, 0.9, 0.0, 0.0),
        };
    }
}

fn nearest(address: ImageAddressMode) -> ImageSampler {
    ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: address,
        address_mode_v: address,
        mag_filter: ImageFilterMode::Nearest,
        min_filter: ImageFilterMode::Nearest,
        ..default()
    })
}

/// A repeating texture with hard texels.
pub fn texture(width: u32, height: u32, rgba: Vec<u8>) -> Image {
    let mut image = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    );
    image.sampler = nearest(ImageAddressMode::Repeat);
    image
}
