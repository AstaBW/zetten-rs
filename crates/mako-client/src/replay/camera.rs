//! A câmera que voa (`FreeCamera` do Java). Anda em tempo real, mesmo com o replay parado ou em câmera lenta.

const MIN_SPEED: f64 = 1.0;
const MAX_SPEED: f64 = 80.0;
/// Em quanto tempo ela chega perto da velocidade pedida (s): nem dura, nem escorregadia.
const EASE: f64 = 0.09;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FreeCamera {
    pub at: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
    /// Blocos por segundo.
    pub speed: f64,
    velocity: [f64; 3],
}

impl Default for FreeCamera {
    fn default() -> Self {
        Self {
            at: [0.0; 3],
            yaw: 0.0,
            pitch: 0.0,
            speed: 10.0,
            velocity: [0.0; 3],
        }
    }
}

impl FreeCamera {
    pub fn put(&mut self, at: [f64; 3], yaw: f32, pitch: f32) {
        *self = Self {
            at,
            yaw,
            pitch: pitch.clamp(-90.0, 90.0),
            speed: self.speed,
            velocity: [0.0; 3],
        };
    }

    pub fn turn(&mut self, yaw: f32, pitch: f32) {
        self.yaw += yaw;
        self.pitch = (self.pitch + pitch).clamp(-90.0, 90.0);
    }

    pub fn faster(&mut self, steps: i32) {
        self.speed = (self.speed * 1.2f64.powi(steps)).clamp(MIN_SPEED, MAX_SPEED);
    }

    /// `forward` 1 para onde olha; `strafe` 1 para a esquerda (como o jogo); `up` 1 sobe.
    pub fn fly(&mut self, seconds: f64, [forward, strafe, up]: [f64; 3], boost: bool) {
        let dt = seconds.clamp(0.0, 0.1);
        let (sin, cos) = f64::from(self.yaw).to_radians().sin_cos();
        let wish = [
            -sin * forward + cos * strafe,
            up,
            cos * forward + sin * strafe,
        ];
        let len = wish.iter().map(|axis| axis * axis).sum::<f64>().sqrt();
        let speed = if len < 1e-6 {
            0.0
        } else {
            self.speed * if boost { 3.0 } else { 1.0 } / len.max(1.0)
        };
        let follow = 1.0 - (-dt / EASE).exp();
        for ((velocity, at), wish) in self.velocity.iter_mut().zip(&mut self.at).zip(wish) {
            *velocity += (wish * speed - *velocity) * follow;
            *at += *velocity * dt;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zetten_replay_camera_flies_where_it_looks_and_stops_softly() {
        let mut camera = FreeCamera::default();
        camera.put([0.0, 70.0, 0.0], 0.0, 120.0);
        assert_eq!(camera.pitch, 90.0);
        for _ in 0..60 {
            camera.fly(1.0 / 60.0, [1.0, 0.0, 0.0], false);
        }
        let z = camera.at[2];
        assert!((8.5..10.0).contains(&z), "{z}");
        assert!(camera.at[0].abs() < 1e-9);
        for _ in 0..60 {
            camera.fly(1.0 / 60.0, [0.0; 3], false);
        }
        assert!((0.5..1.2).contains(&(camera.at[2] - z)));
        camera.faster(100);
        assert_eq!(camera.speed, MAX_SPEED);
        camera.faster(-100);
        assert_eq!(camera.speed, MIN_SPEED);
    }
}
