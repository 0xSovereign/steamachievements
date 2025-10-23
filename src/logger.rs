use std::io::Write;

pub fn init() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .format(|buf, record| {
            let target = record.target().replace("steamachievements_lib::", "");
            writeln!(
                buf,
                "[{:<5}] [{}] {}",
                record.level(),
                target,
                record.args()
            )
        })
        .init();
}
