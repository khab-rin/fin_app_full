use serde::{Deserialize, Serialize};

use crate::Status;
use crate::primitives::frozen::text::{BoxUuid, CompInn, Email, FirstName, Kpp, MidName, Password, PersInn, Phone, Snils, SurName};
use crate::service::auth_service::general::SessionUser;

#[derive(Serialize, Deserialize, Debug, ts_rs::TS)]
pub struct SessionUserToken {
    pub user: SessionUser,
    pub token: BoxUuid
}

#[derive(Serialize, Deserialize, Debug, ts_rs::TS)]
pub enum AuthStep {
    CallIn { phone: Phone, external_id: String, text: AuthInfo },
    CallInWaiting { text: AuthInfo },

    Loading { text: AuthInfo },
    
    NickName { text: AuthInfo },

    Password {text: AuthInfo},
    
    RegisterStep1 {text: AuthInfo},
    RegisterStep1Duplicate {
        sur_name: String,
        first_name: String,
        mid_name: String,
        pers_inn: String,
        snils: String,
        comp_inn: String,
        kpp: String,
        phone: String,
        email: String,
        text: AuthInfo
    },
    RegisterStep1Success {
        doc_name: String,
        doc_file: Vec<u8>,
        json_name: String,  
        json_file: Vec<u8>,
        text: AuthInfo
    },
    RegisterStep2 {text: AuthInfo},
    
    SuccessFull { session_user_token: Box<SessionUserToken> },
    SuccessShort {},
    
    TokenDevicePairMiss { text: AuthInfo },
    TryLater { text: AuthInfo },  
}

#[derive(Serialize, Deserialize, Clone, Debug, ts_rs::TS,)]
pub enum AuthInfo {
    BackApiError,

    CallIn,

    CallInnTimeOut,

    CallInWaiting,

    ClientApiQueryError,

    ClientApiSystemError,

	ConnectionError,

    InitInfo,

    IllegalAccess,

    LoadingInfo,

	MissCompany,

    MissToken,

    MissUserNeedRegistration,

	NeedSync,

    NewUserInSystem,

    RegisterStep1,

    RegisterStep1Success,

    RegisterStep2,

    UserAlreadyExists,

    WrongPassword,

    WrongSignFile,

    Nothing,
    
}

impl AuthStep {
	pub fn process_info(&mut self, err: &Status) {
		if let Self::TryLater { text } = self {
			match err {
				Status::ConnectProblems => *text = AuthInfo::ConnectionError,
				Status::SqlSyncError => *text = AuthInfo::NeedSync,
				_ => {}
			}
		}
	}
}

impl AuthStep {
	pub fn from_err(err: &Status) -> Self {
		let info: AuthInfo = match err {
			Status::ConnectProblems => AuthInfo::ConnectionError,
			Status::SqlSyncError => AuthInfo::NeedSync,
			Status::BackApiError => AuthInfo::BackApiError,
			_ => AuthInfo::ClientApiQueryError
		};
		Self::TryLater { text: info }
	}
}


#[derive(Serialize, Deserialize, Debug)]
pub struct TokenDeviceData {
    pub token: BoxUuid,
    pub device_id: BoxUuid
}

#[derive(Serialize, Deserialize, Debug, ts_rs::TS)]
pub struct PasswordDataClientShort {
    pub password: String,
    pub pers_inn: PersInn,
    pub comp_inn: CompInn,
    pub kpp: Kpp
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PasswordDataClient {
    pub password: String,
    pub device_id: BoxUuid,
    pub pers_inn: PersInn,
    pub comp_inn: CompInn,
    pub kpp: Kpp
}

#[derive(Serialize, Deserialize, Debug)]
pub struct PasswordDataBackApi {
    pub user_id: BoxUuid, 
    pub phone: Phone,
    pub password_hash: String,
    pub token: Option<BoxUuid>
}

#[derive(Deserialize, Debug)]
pub struct WarnEmailData {
    pub email: Email,
    pub pers_inn: PersInn,
    pub comp_inn: CompInn,
    pub kpp: Kpp
}

#[derive(Serialize, Deserialize, Debug, ts_rs::TS)]
pub struct ExternalDeviceData {
    pub external_id: String, 
    pub device_id: BoxUuid,
}


#[derive(Deserialize, Debug)]
pub enum SmsRuResponseTextCode {
    #[serde(rename = "400")]
    Polling,
    #[serde(rename = "401")]
    SuccessConfirmed,
    #[serde(rename = "402")]
    TimeOut,
    UnknownCode
}

#[derive(Deserialize, Debug)]
pub struct SmsruCallResponse {
    pub status: String,
    pub status_code: i32,
    pub check_id: Option<String>,
    pub call_phone: Option<Phone>,
    pub call_phone_pretty: Option<String>,
    pub call_phone_html: Option<String>
}

#[derive(Deserialize, Debug)]
pub struct SmsruGetResResponse {
    pub status: String,
    pub status_code: i32,
    pub check_status: Option<i32>,
    pub check_status_text: Option<String>,
}


#[derive(Serialize, Deserialize, Debug, Clone, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
pub struct RegInitData {
    pub sur_name: SurName,
    pub first_name: FirstName,
    pub mid_name: Option<MidName>,
    pub pers_inn: PersInn,
    pub snils: Snils,
    pub comp_inn: CompInn,
    pub kpp: Kpp,
    pub phone: Phone,
    pub email: Email,
    pub password: Password,
    pub device_id: BoxUuid
}


#[derive(Serialize, Deserialize, Debug, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename_all = "camelCase")]
pub struct RegFilesPathData {
	pub is_demo: bool,
    pub json_path: String,  
    pub sign_path: String, 
}

#[allow(dead_code)]
#[derive(ts_rs::TS)]
pub struct AuthTSRS {
    auth_step: AuthStep,
    passw_data: PasswordDataClientShort,
    reg_init_data: RegInitData,
    reg_files_data: RegFilesPathData,
    
}
