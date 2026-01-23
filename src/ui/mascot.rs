pub const FRAME_COUNT: usize = 3;

pub const FRAMES: [&str; FRAME_COUNT] = [
    r#"    ___
   (o o)    ~
  (  >  )  ~~~
   ~~~~~  ~~~~~"#,
    r#"     ___
    (o o)   ~~
   (  >  ) ~~~~
  ~~~~~ ~~~~~~"#,
    r#"      ___
     (o o)  ~~~
    (  >  )~~~~~
   ~~~~~  ~~~~~"#,
];

pub fn frame_index_from_angle(angle: f64) -> usize {
    let normalized = angle / std::f64::consts::TAU;
    let index = (normalized * FRAME_COUNT as f64) as usize;

    index.min(FRAME_COUNT - 1)
}
