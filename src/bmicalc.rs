pub struct Calc {
    pub bmi: f32,
    pub bmr: f32
}

pub struct FinalCalc {
    pub gender: Gender,
    pub weight: f32,
    pub height: f32,
    pub age: u8,
    pub calc: Calc
}

impl FinalCalc {
    pub fn calc_bmi(&mut self) {
        self.calc.bmi = (self.weight / (self.height * self.height) * 10.0).trunc() / 10.0
    }
    pub fn calc_bmr(&mut self) {
        let c_age: f32 = self.age as f32;
        self.calc.bmr = ((10 as f32 * self.weight + 6.25 * (self.height * 100 as f32) - 5 as f32 * c_age + self.gender.get_bmr_sig()) * 10.0).trunc() / 10.0;
    }
}

pub enum Gender {
    Male,
    Female
}

impl Gender {
    pub fn from_string(s: &str) -> Option<Gender> {
        match s.to_lowercase().as_str() {
            "male" => Some(Gender::Male),
            "female" => Some(Gender::Female),
            _ => None
        }
    }

    //pub fn to_string(&self) -> &str {
    //    match &self {
    //        Self::Male => "male",
    //        Self::Female => "female",
    //    }
    //}

    fn get_bmr_sig(&self) -> f32 {
        match &self {
            Self::Male => 5.0,
            Self::Female => -161.0,
        }
    }
}