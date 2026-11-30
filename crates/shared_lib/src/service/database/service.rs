use serde::{Serialize, Deserialize};


use crate::Status;
use crate::sql_models::company::implements::Company;
use crate::sql_models::person::implements::Person;
use crate::sql_models::contracts::implements::Contract;
use crate::sql_models::operation::implements::Operation;
use crate::primitives::frozen::text::{BoxUuid};

#[derive(Serialize, Deserialize, Debug, ts_rs::TS)]
pub enum DatabaseStep {
	Loading { text: DatabaseInfo },

	SyncCompanysToServer {companys: Vec<Company>},
	SyncCompanysToClient {del_companys: Vec<Company>, server_companys: Vec<Company>},

	SyncPersons {text: DatabaseInfo, persons: Vec<Person>, user_id: BoxUuid},
	
	SyncContracts {text: DatabaseInfo, contracts: Vec<Contract>, companys: Vec<Company>, user_id: BoxUuid},

	SyncOperations {text: DatabaseInfo, operations: Vec<Operation>, companys: Vec<Company>, user_id: BoxUuid},
	
	SyncSuccess {text: DatabaseInfo},

	TryLater {text: DatabaseInfo },	
}

#[derive(Serialize, Deserialize, Debug, ts_rs::TS)]
pub enum DatabaseInfo {
    AccessDenied,
	
    BackApiError,

    ClientServiceError,

	ConnectionError,

	DataBaseSyncSuccess,

	Loading,

	MissPower,

	MissUser,

	Nothing,

	SqlSyncSuccess,

	SqlNeedSync,
}

impl DatabaseStep {
	pub fn process_info(&mut self, err: &Status) {
		if let Self::TryLater { text } = self {
			match err {
				Status::ConnectProblems => *text = DatabaseInfo::ConnectionError,
				Status::SqlSyncError => *text = DatabaseInfo::SqlNeedSync,
				_ => {}
			}
		}
	}
}

impl DatabaseStep {
	pub fn from_err(err: &Status) -> Self {
		let info: DatabaseInfo = match err {
			Status::ConnectProblems => DatabaseInfo::ConnectionError,
			Status::SqlSyncError => DatabaseInfo::SqlNeedSync,
			Status::BackApiError => DatabaseInfo::BackApiError,
			_ => DatabaseInfo::ClientServiceError
		};
		Self::TryLater { text: info }
	}
}

#[derive(Serialize, Deserialize, Debug, ts_rs::TS)]
pub struct DatabaseStepRSTS {
	database_step: DatabaseStep,
	database_info: DatabaseInfo
}