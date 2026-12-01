use rust_decimal::prelude::ToPrimitive;
use serde::{Serialize, Deserialize};

use crate::Status;
use crate::primitives::frozen::text::{RubF, Date, BoxUuid};
use crate::service::reports::fns_xsd_shemas::usn_1152017_decl::UsnDeclQuaterAmnts;

#[derive(Serialize, Deserialize, Debug, ts_rs::TS)]
pub enum ReportStep {
	FnsReports { text: ReportInfo },

	HomeReports {text: ReportInfo },

	Loading { text: ReportInfo },

	SaveFiles { 
		text: ReportInfo, 
		xml_name: String,
		xml_file: Vec<u8>,
		pdf_name: String, 
		pdf_file: Vec<u8> 
	},
	TryLater {text: ReportInfo },
	
}


#[derive(Serialize, Deserialize, Debug, ts_rs::TS)]
pub enum ReportInfo {
    BackApiError,

    ClientServiceError,

	ConnectionError,

	DataBaseSyncSuccess,

	HomeReports,

	FnsReports,

	Loading,

	MissPower,

	MissUser,

	Notning,

	SaveFiles,

	SqlSyncSuccess,

	SqlNeedSync,

	WrongYear
}


impl ReportStep {
	pub fn process_info(&mut self, err: &Status) {
		if let Self::TryLater { text } = self {
			match err {
				Status::ConnectProblems => *text = ReportInfo::ConnectionError,
				Status::SqlSyncError => *text = ReportInfo::SqlNeedSync,
				_ => {}
			}
		}
	}
}

impl ReportStep {
	pub fn from_err(err: &Status) -> Self {
		let info: ReportInfo = match err {
			Status::ConnectProblems => ReportInfo::ConnectionError,
			Status::SqlSyncError => ReportInfo::SqlNeedSync,
			Status::BackApiError => ReportInfo::BackApiError,
			_ => ReportInfo::ClientServiceError
		};
		Self::TryLater { text: info }
	}
}


#[derive(Serialize, Deserialize, Debug, ts_rs::TS)]
pub enum FnsReportType {
    #[serde(rename = "Декларация УСН (Доходы 6%)")]
    UsnDeclSix,

    #[serde(rename = "Декларация УСН (Доходы - Расходы 15%)")]
    UsnDeclFifteen,

    #[serde(rename = "Уведомление УСН (Доходы 6%)")]
    UsnNotifSix,

    #[serde(rename = "Уведомление УСН (Доходы - Расходы 15%)")]
    UsnNotifFifteen,
}

impl FnsReportType {
	pub fn get_all_fns_report_types() -> Vec<FnsReportType> {
		vec![
			Self::UsnDeclSix,
			Self::UsnDeclFifteen,
			Self::UsnNotifSix,
			Self::UsnNotifFifteen
		]
	}
}

#[derive(Serialize, Deserialize, Debug)]
pub struct QuartDates {
	pub start: Date,
	pub q1: Date,
	pub q2: Date,
	pub q3: Date,
	pub q4: Date
}

#[derive(Serialize, Deserialize, Debug)]
pub struct QuartCummulAmnt {
	pub q1: RubF,
	pub q2: RubF,
	pub q3: RubF,
	pub q4: RubF
}

impl QuartCummulAmnt {
	pub fn into_fns_quater_amnts(&self) -> UsnDeclQuaterAmnts {
		UsnDeclQuaterAmnts {
			first_qu: self.q1.round().to_i64(),
			second_qu: self.q2.round().to_i64(),
			third_qu: self.q3.round().to_i64(),
			fourth_qu: self.q4.round().to_i64().unwrap_or(0)
		}
	}
}

#[derive(Serialize, Deserialize, Debug)]
pub struct VerifyPowersResult {
	pub is_manager: bool,
	pub mchd_uuid: Option<BoxUuid>
}




#[derive(Serialize, Deserialize, Debug, ts_rs::TS)]
pub struct ReportTSTS {
	report_step: ReportStep,
	report_info: ReportInfo,
	fns_report_type: FnsReportType
}
