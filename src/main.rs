enum AppState {
    Idle,
    ReadSensor,
    ValidateData,
    UploadData,
    HandleError,
}
#[warn(dead_code)]
struct SensorData {
    temperature: f32,
    humidity: f32,
    valid: bool,
}

struct App {
    state: AppState,
    last_data: Option<SensorData>,
}

impl App {
    fn new() -> Self {
        App {
            state: AppState::Idle,
            last_data: None,
        }
    }

    fn run(&mut self) {
        loop {
            match self.state {
                AppState::Idle => {
                    self.state = AppState::ReadSensor;
                }

                AppState::ReadSensor => {
                    let data = self.read_sensors();
                    self.last_data = Some(data);
                    self.state = AppState::ValidateData;
                }

                AppState::ValidateData => {
                    if let Some(ref data) = self.last_data {
                        if self.validate_data(data) {
                            self.state = AppState::UploadData;
                        } else {
                            self.state = AppState::HandleError;
                        }
                    }
                }

                AppState::UploadData => {
                    if let Some(ref data) = self.last_data {
                        self.upload_data(data);
                        self.state = AppState::Idle;
                    }
                }

                AppState::HandleError => {
                    self.handle_error();
                    self.state = AppState::Idle;
                }
            }
        }
    }
    
    fn read_sensors(&self) -> SensorData {
        SensorData {
            temperature: 25.0,
            humidity: 50.0,
            valid: true,
        }
    }

    fn validate_data(&self, data: &SensorData) -> bool {
        data.temperature >= -40.0 && data.temperature <= 85.0 &&
        data.humidity >= 0.0 && data.humidity <= 100.0
    }

    fn upload_data(&self, data: &SensorData) {
        println!("Uploading data: Temp: {}, Humidity: {}", data.temperature, data.humidity);
    }

    fn handle_error(&self) {
        println!("An error occurred. Handling error...");
    }
}

fn main() {
    let mut app = App::new();
    app.run();
}
