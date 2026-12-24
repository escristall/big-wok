//! Pictures without a window: the finished picture is drawn to an image, which is written to
//! disk. Also decides how much time passes in each frame, because here that is not up to a clock.

use crate::{options::Options, psx::Projector};
use bevy::{
    app::ScheduleRunnerPlugin,
    camera::RenderTarget,
    platform::time::Instant,
    prelude::*,
    render::{
        Render, RenderApp,
        render_resource::{PipelineCache, TextureFormat},
        view::screenshot::{Screenshot, ScreenshotCaptured},
    },
    window::ExitCondition,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};

/// Nothing should take this long, even compiling every shader on a slow machine without a GPU.
const PATIENCE: Duration = Duration::from_secs(240);
/// Seconds of the day that pass in each frame while running up to the moment.
const STEP: f32 = 0.04;

pub fn add_default_plugins(app: &mut App, options: &Options) {
    let headless = options.screenshot.is_some();
    let window = Window {
        // Seen in a title bar, so it is the name of the restaurant and nothing else.
        title: "大锅".into(),
        canvas: Some("#game".into()),
        fit_canvas_to_parent: true,
        ..default()
    };
    let plugins = DefaultPlugins.set(WindowPlugin {
        primary_window: (!headless).then_some(window),
        exit_condition: if headless {
            ExitCondition::DontExit
        } else {
            ExitCondition::OnAllClosed
        },
        ..default()
    });
    if headless {
        // Neither a display nor a sound card is needed.
        let plugins = plugins
            .disable::<bevy::winit::WinitPlugin>()
            .disable::<bevy::audio::AudioPlugin>();
        app.add_plugins((plugins, ScheduleRunnerPlugin::run_loop(Duration::ZERO)));
    } else {
        app.add_plugins(plugins);
    }
}

/// How much of the day passes this frame.
#[derive(Resource, Default)]
pub struct Tempo {
    pub delta: f32,
}

#[derive(Resource)]
struct Canvas(Handle<Image>);

/// Consecutive frames, counted in the render world, with every shader compiled.
/// Pipelines compile in the background, and whatever is not ready is silently not drawn.
#[derive(Resource, Clone, Default)]
struct ReadyFrames(Arc<AtomicU32>);

/// Set by the observer when a picture has reached the disk.
#[derive(Resource, Default)]
struct Developed(u32);

pub fn plugin(app: &mut App) {
    let ready = ReadyFrames::default();
    app.insert_resource(ready.clone())
        .init_resource::<Tempo>()
        .init_resource::<Developed>()
        .add_systems(PostStartup, aim_at_canvas)
        .add_systems(First, tempo.after(bevy::time::TimeSystems));
    if let Some(render) = app.get_sub_app_mut(RenderApp) {
        render
            .insert_resource(ready)
            .add_systems(Render, count_ready);
    }
}

fn count_ready(cache: Res<PipelineCache>, ready: Res<ReadyFrames>) {
    if cache.waiting_pipelines().next().is_none() {
        ready.0.fetch_add(1, Ordering::Relaxed);
    } else {
        ready.0.store(0, Ordering::Relaxed);
    }
}

fn aim_at_canvas(
    options: Res<Options>,
    camera: Single<Entity, With<Projector>>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
) {
    if options.screenshot.is_some() {
        let (w, h) = options.size;
        let image = Image::new_target_texture(w, h, TextureFormat::Rgba8UnormSrgb, None);
        let image = images.add(image);
        commands
            .entity(*camera)
            .insert(RenderTarget::Image(image.clone().into()));
        commands.insert_resource(Canvas(image));
    }
}

struct Sitting {
    started: Instant,
    /// Run-up already shown, in seconds.
    run: f32,
    asked: u32,
    settle: u32,
}

impl Default for Sitting {
    fn default() -> Self {
        Self {
            started: Instant::now(),
            run: 0.0,
            asked: 0,
            settle: 0,
        }
    }
}

/// With a window, time is time. Without one: run up to the moment, wait for the shaders, then
/// alternate between taking a picture and letting a little time pass.
#[allow(clippy::too_many_arguments)]
fn tempo(
    mut tempo: ResMut<Tempo>,
    mut sitting: Local<Sitting>,
    time: Res<Time<Real>>,
    options: Res<Options>,
    ready: Res<ReadyFrames>,
    developed: Res<Developed>,
    canvas: Option<Res<Canvas>>,
    mut exit: MessageWriter<AppExit>,
    mut commands: Commands,
) {
    tempo.delta = 0.0;
    let Some(path) = options.screenshot.clone() else {
        tempo.delta = time.delta_secs().min(0.1);
        return;
    };
    let Some(canvas) = canvas else { return };
    if sitting.started.elapsed() > PATIENCE + Duration::from_secs(u64::from(options.frames)) {
        error!("no picture after {:?}", sitting.started.elapsed());
        exit.write(AppExit::error());
        return;
    }
    if sitting.run + STEP * 0.5 < options.run_up() {
        sitting.run += STEP;
        tempo.delta = STEP;
        return;
    }
    if ready.0.load(Ordering::Relaxed) < 4 {
        return;
    }
    if developed.0 < sitting.asked {
        return;
    }
    if sitting.asked == options.frames {
        exit.write(AppExit::Success);
        return;
    }
    if sitting.settle == 0 {
        // Two frames: one for time to pass, one for the picture to have been drawn.
        sitting.settle = 2;
        if sitting.asked > 0 {
            tempo.delta = options.every;
        }
        return;
    }
    sitting.settle -= 1;
    if sitting.settle > 0 {
        return;
    }
    let path = if options.frames > 1 {
        let (stem, extension) = path.rsplit_once('.').unwrap_or((&path, "png"));
        format!("{stem}_{:03}.{extension}", sitting.asked)
    } else {
        path
    };
    sitting.asked += 1;
    commands.spawn(Screenshot::image(canvas.0.clone())).observe(
        move |shot: On<ScreenshotCaptured>,
              mut developed: ResMut<Developed>,
              mut exit: MessageWriter<AppExit>| {
            match save(&shot.image, &path) {
                Ok(()) => developed.0 += 1,
                Err(e) => {
                    error!("{path}: {e}");
                    exit.write(AppExit::error());
                }
            }
        },
    );
}

fn save(image: &Image, path: &str) -> Result<(), String> {
    let picture = image
        .clone()
        .try_into_dynamic()
        .map_err(|e| e.to_string())?
        .to_rgb8();
    let first = picture.pixels().next();
    if picture.pixels().all(|p| Some(p) == first) {
        return Err("the picture is a single flat colour, so nothing was drawn".into());
    }
    if let Some(dir) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    picture.save(path).map_err(|e| e.to_string())?;
    println!("wrote {path}");
    Ok(())
}
