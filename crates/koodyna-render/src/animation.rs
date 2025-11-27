//! Animation playback for state data visualization.
//!
//! Provides animation controls for playing back simulation results over time.

use std::time::{Duration, Instant};

/// Animation playback state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum PlaybackState {
    /// Animation is stopped at current frame
    #[default]
    Stopped,
    /// Animation is playing forward
    Playing,
    /// Animation is paused
    Paused,
    /// Animation is playing in reverse
    Reverse,
}

/// Animation loop mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LoopMode {
    /// Play once and stop at the end
    #[default]
    Once,
    /// Loop continuously from start
    Loop,
    /// Play forward then backward (ping-pong)
    PingPong,
}

/// Animation controller for managing playback of simulation states.
#[derive(Debug, Clone)]
pub struct AnimationController {
    /// Current frame index (0-indexed)
    current_frame: usize,
    /// Total number of frames
    frame_count: usize,
    /// Frame times (from simulation)
    frame_times: Vec<f32>,
    /// Playback state
    state: PlaybackState,
    /// Loop mode
    loop_mode: LoopMode,
    /// Playback speed multiplier (1.0 = real time)
    speed: f32,
    /// Frames per second for playback (independent of simulation time)
    fps: f32,
    /// Use real simulation time for playback
    use_real_time: bool,
    /// Last update instant
    last_update: Option<Instant>,
    /// Accumulated time since last frame change
    accumulated_time: f32,
    /// Direction for ping-pong mode (true = forward)
    ping_pong_forward: bool,
}

impl Default for AnimationController {
    fn default() -> Self {
        Self {
            current_frame: 0,
            frame_count: 0,
            frame_times: Vec::new(),
            state: PlaybackState::Stopped,
            loop_mode: LoopMode::Loop,
            speed: 1.0,
            fps: 30.0,
            use_real_time: false,
            last_update: None,
            accumulated_time: 0.0,
            ping_pong_forward: true,
        }
    }
}

impl AnimationController {
    /// Create a new animation controller.
    pub fn new() -> Self {
        Self::default()
    }

    /// Set up animation with frame count and optional frame times.
    pub fn setup(&mut self, frame_count: usize, frame_times: Option<Vec<f32>>) {
        self.frame_count = frame_count;
        self.frame_times = frame_times.unwrap_or_else(|| {
            // Generate default frame times (1 second per frame)
            (0..frame_count).map(|i| i as f32).collect()
        });
        self.current_frame = 0;
        self.state = PlaybackState::Stopped;
        self.accumulated_time = 0.0;
        self.ping_pong_forward = true;
    }

    /// Get the current frame index.
    pub fn current_frame(&self) -> usize {
        self.current_frame
    }

    /// Get the total frame count.
    pub fn frame_count(&self) -> usize {
        self.frame_count
    }

    /// Get the current simulation time.
    pub fn current_time(&self) -> f32 {
        self.frame_times
            .get(self.current_frame)
            .copied()
            .unwrap_or(0.0)
    }

    /// Get the total simulation time.
    pub fn total_time(&self) -> f32 {
        self.frame_times.last().copied().unwrap_or(0.0)
    }

    /// Get the playback state.
    pub fn state(&self) -> PlaybackState {
        self.state
    }

    /// Check if animation is playing (forward or reverse).
    pub fn is_playing(&self) -> bool {
        matches!(self.state, PlaybackState::Playing | PlaybackState::Reverse)
    }

    /// Get the playback speed.
    pub fn speed(&self) -> f32 {
        self.speed
    }

    /// Set the playback speed.
    pub fn set_speed(&mut self, speed: f32) {
        self.speed = speed.clamp(0.1, 10.0);
    }

    /// Get the FPS setting.
    pub fn fps(&self) -> f32 {
        self.fps
    }

    /// Set the FPS for playback.
    pub fn set_fps(&mut self, fps: f32) {
        self.fps = fps.clamp(1.0, 120.0);
    }

    /// Get the loop mode.
    pub fn loop_mode(&self) -> LoopMode {
        self.loop_mode
    }

    /// Set the loop mode.
    pub fn set_loop_mode(&mut self, mode: LoopMode) {
        self.loop_mode = mode;
    }

    /// Start playing forward.
    pub fn play(&mut self) {
        self.state = PlaybackState::Playing;
        self.last_update = Some(Instant::now());
        self.ping_pong_forward = true;
    }

    /// Start playing in reverse.
    pub fn play_reverse(&mut self) {
        self.state = PlaybackState::Reverse;
        self.last_update = Some(Instant::now());
        self.ping_pong_forward = false;
    }

    /// Pause playback.
    pub fn pause(&mut self) {
        self.state = PlaybackState::Paused;
    }

    /// Stop playback and reset to first frame.
    pub fn stop(&mut self) {
        self.state = PlaybackState::Stopped;
        self.current_frame = 0;
        self.accumulated_time = 0.0;
        self.ping_pong_forward = true;
    }

    /// Toggle between play and pause.
    pub fn toggle_playback(&mut self) {
        match self.state {
            PlaybackState::Playing | PlaybackState::Reverse => self.pause(),
            PlaybackState::Paused | PlaybackState::Stopped => self.play(),
        }
    }

    /// Go to the first frame.
    pub fn first_frame(&mut self) {
        self.current_frame = 0;
    }

    /// Go to the last frame.
    pub fn last_frame(&mut self) {
        if self.frame_count > 0 {
            self.current_frame = self.frame_count - 1;
        }
    }

    /// Go to the next frame.
    pub fn next_frame(&mut self) {
        if self.current_frame < self.frame_count.saturating_sub(1) {
            self.current_frame += 1;
        }
    }

    /// Go to the previous frame.
    pub fn prev_frame(&mut self) {
        if self.current_frame > 0 {
            self.current_frame -= 1;
        }
    }

    /// Set the current frame directly.
    pub fn set_frame(&mut self, frame: usize) {
        if self.frame_count > 0 {
            self.current_frame = frame.min(self.frame_count - 1);
        }
    }

    /// Set frame by normalized position [0, 1].
    pub fn set_normalized_position(&mut self, t: f32) {
        if self.frame_count > 0 {
            let t = t.clamp(0.0, 1.0);
            self.current_frame = ((self.frame_count - 1) as f32 * t).round() as usize;
        }
    }

    /// Get normalized position [0, 1].
    pub fn normalized_position(&self) -> f32 {
        if self.frame_count <= 1 {
            0.0
        } else {
            self.current_frame as f32 / (self.frame_count - 1) as f32
        }
    }

    /// Update the animation. Call this every frame.
    /// Returns true if the current frame changed.
    pub fn update(&mut self) -> bool {
        if !self.is_playing() || self.frame_count == 0 {
            return false;
        }

        let now = Instant::now();
        let delta = self
            .last_update
            .map(|last| now.duration_since(last).as_secs_f32())
            .unwrap_or(0.0);
        self.last_update = Some(now);

        // Calculate time per frame
        let time_per_frame = if self.use_real_time && self.frame_times.len() > 1 {
            // Use actual simulation time differences
            let next_frame = if self.ping_pong_forward || self.state == PlaybackState::Playing {
                (self.current_frame + 1).min(self.frame_count - 1)
            } else {
                self.current_frame.saturating_sub(1)
            };
            let current_time = self.frame_times[self.current_frame];
            let next_time = self.frame_times[next_frame];
            (next_time - current_time).abs() / self.speed
        } else {
            // Use fixed FPS
            1.0 / (self.fps * self.speed)
        };

        self.accumulated_time += delta;

        if self.accumulated_time < time_per_frame {
            return false;
        }

        self.accumulated_time -= time_per_frame;

        // Advance frame
        let old_frame = self.current_frame;
        self.advance_frame();

        old_frame != self.current_frame
    }

    /// Advance to the next frame based on playback state and loop mode.
    fn advance_frame(&mut self) {
        let forward = match self.state {
            PlaybackState::Playing => true,
            PlaybackState::Reverse => false,
            _ => return,
        };

        // For ping-pong mode, use internal direction
        let actual_forward = if self.loop_mode == LoopMode::PingPong {
            self.ping_pong_forward
        } else {
            forward
        };

        if actual_forward {
            if self.current_frame < self.frame_count - 1 {
                self.current_frame += 1;
            } else {
                // At the end
                match self.loop_mode {
                    LoopMode::Once => {
                        self.state = PlaybackState::Stopped;
                    }
                    LoopMode::Loop => {
                        self.current_frame = 0;
                    }
                    LoopMode::PingPong => {
                        self.ping_pong_forward = false;
                        if self.current_frame > 0 {
                            self.current_frame -= 1;
                        }
                    }
                }
            }
        } else {
            if self.current_frame > 0 {
                self.current_frame -= 1;
            } else {
                // At the beginning
                match self.loop_mode {
                    LoopMode::Once => {
                        self.state = PlaybackState::Stopped;
                    }
                    LoopMode::Loop => {
                        self.current_frame = self.frame_count.saturating_sub(1);
                    }
                    LoopMode::PingPong => {
                        self.ping_pong_forward = true;
                        if self.current_frame < self.frame_count - 1 {
                            self.current_frame += 1;
                        }
                    }
                }
            }
        }
    }

    /// Get frame info for display.
    pub fn frame_info(&self) -> FrameInfo {
        FrameInfo {
            current_frame: self.current_frame,
            total_frames: self.frame_count,
            current_time: self.current_time(),
            total_time: self.total_time(),
            state: self.state,
            speed: self.speed,
        }
    }
}

/// Frame information for display.
#[derive(Debug, Clone, Copy)]
pub struct FrameInfo {
    /// Current frame index (0-indexed)
    pub current_frame: usize,
    /// Total number of frames
    pub total_frames: usize,
    /// Current simulation time
    pub current_time: f32,
    /// Total simulation time
    pub total_time: f32,
    /// Playback state
    pub state: PlaybackState,
    /// Playback speed
    pub speed: f32,
}

impl FrameInfo {
    /// Format frame info as string.
    pub fn format(&self) -> String {
        format!(
            "Frame {}/{} | Time: {:.4}s / {:.4}s | Speed: {:.1}x",
            self.current_frame + 1,
            self.total_frames,
            self.current_time,
            self.total_time,
            self.speed
        )
    }

    /// Format frame number only.
    pub fn format_frame(&self) -> String {
        format!("{}/{}", self.current_frame + 1, self.total_frames)
    }

    /// Format time only.
    pub fn format_time(&self) -> String {
        format!("{:.4}s", self.current_time)
    }
}

/// Animation event for callbacks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AnimationEvent {
    /// Frame changed
    FrameChanged(usize),
    /// Playback started
    Started,
    /// Playback paused
    Paused,
    /// Playback stopped
    Stopped,
    /// Reached end of animation
    Ended,
    /// Loop completed
    LoopCompleted,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_animation_setup() {
        let mut anim = AnimationController::new();
        anim.setup(10, None);

        assert_eq!(anim.frame_count(), 10);
        assert_eq!(anim.current_frame(), 0);
        assert_eq!(anim.state(), PlaybackState::Stopped);
    }

    #[test]
    fn test_frame_navigation() {
        let mut anim = AnimationController::new();
        anim.setup(5, None);

        anim.next_frame();
        assert_eq!(anim.current_frame(), 1);

        anim.next_frame();
        anim.next_frame();
        assert_eq!(anim.current_frame(), 3);

        anim.prev_frame();
        assert_eq!(anim.current_frame(), 2);

        anim.first_frame();
        assert_eq!(anim.current_frame(), 0);

        anim.last_frame();
        assert_eq!(anim.current_frame(), 4);
    }

    #[test]
    fn test_frame_bounds() {
        let mut anim = AnimationController::new();
        anim.setup(3, None);

        // Can't go before first frame
        anim.prev_frame();
        assert_eq!(anim.current_frame(), 0);

        // Can't go past last frame
        anim.last_frame();
        anim.next_frame();
        assert_eq!(anim.current_frame(), 2);
    }

    #[test]
    fn test_playback_toggle() {
        let mut anim = AnimationController::new();
        anim.setup(5, None);

        assert_eq!(anim.state(), PlaybackState::Stopped);

        anim.toggle_playback();
        assert_eq!(anim.state(), PlaybackState::Playing);

        anim.toggle_playback();
        assert_eq!(anim.state(), PlaybackState::Paused);

        anim.toggle_playback();
        assert_eq!(anim.state(), PlaybackState::Playing);
    }

    #[test]
    fn test_normalized_position() {
        let mut anim = AnimationController::new();
        anim.setup(11, None); // 0-10

        anim.set_normalized_position(0.5);
        assert_eq!(anim.current_frame(), 5);

        anim.set_normalized_position(0.0);
        assert_eq!(anim.current_frame(), 0);

        anim.set_normalized_position(1.0);
        assert_eq!(anim.current_frame(), 10);
    }

    #[test]
    fn test_speed_clamp() {
        let mut anim = AnimationController::new();

        anim.set_speed(0.01);
        assert_eq!(anim.speed(), 0.1);

        anim.set_speed(100.0);
        assert_eq!(anim.speed(), 10.0);

        anim.set_speed(2.0);
        assert_eq!(anim.speed(), 2.0);
    }

    #[test]
    fn test_frame_times() {
        let mut anim = AnimationController::new();
        let times = vec![0.0, 0.001, 0.002, 0.003, 0.004];
        anim.setup(5, Some(times));

        assert_eq!(anim.current_time(), 0.0);
        assert_eq!(anim.total_time(), 0.004);

        anim.set_frame(2);
        assert_eq!(anim.current_time(), 0.002);
    }

    #[test]
    fn test_frame_info_format() {
        let mut anim = AnimationController::new();
        let times = vec![0.0, 0.1, 0.2];
        anim.setup(3, Some(times));

        anim.set_frame(1);
        let info = anim.frame_info();

        assert_eq!(info.format_frame(), "2/3");
        assert!(info.format_time().contains("0.1"));
    }
}
