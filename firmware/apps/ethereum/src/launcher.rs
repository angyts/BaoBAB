//! Elephant launcher animation state. No wallet or signing dependencies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ElephantPose { Idle, WalkA, WalkB, Jump, Sit, Wave, Sleep }
pub(crate) struct WelcomeAnimation { pub(crate) x:i32, pub(crate) direction:i32, pub(crate) pose:ElephantPose, frame:u8, next_frame:u64, pose_until:u64, next_roam:u64 }
impl WelcomeAnimation {
    pub(crate) const fn new(x:i32)->Self { Self{x,direction:1,pose:ElephantPose::Idle,frame:0,next_frame:0,pose_until:0,next_roam:0} }
    pub(crate) fn user_activity(&mut self, now:u64) { self.pose=ElephantPose::Idle; self.pose_until=0; self.next_roam=now+7000; }
    pub(crate) fn walk(&mut self, direction:i32) { self.direction=direction; self.x=(self.x+direction*8).clamp(0,70); self.pose=if self.frame&1==0 {ElephantPose::WalkA} else {ElephantPose::WalkB}; self.frame=self.frame.wrapping_add(1); }
    pub(crate) fn jump(&mut self) { self.pose=ElephantPose::Jump; self.pose_until=0; }
    pub(crate) fn sit(&mut self) { self.pose=ElephantPose::Sit; }
    pub(crate) fn wave(&mut self) { self.pose=ElephantPose::Wave; }
    pub(crate) fn tick(&mut self, now:u64)->bool {
        if now < self.next_roam || matches!(self.pose, ElephantPose::Sit | ElephantPose::Sleep) { return false; }
        self.next_roam = now.saturating_add(12_000);
        let direction = if self.x >= 70 { -1 } else if self.x <= 0 { 1 } else { self.direction };
        self.walk(direction);
        true
    }
}

