use serde::{Serialize, Deserialize};

use crate::Status;
use crate::sql_models::operation::implements::OperationRaw;
use crate::sql_models::contracts::implements::Contract;

#[derive(Serialize, Deserialize, Debug, ts_rs::TS)]
pub enum OperationStep {
	AddContractSuccess {contracts: Vec<Contract>, text: OperationInfo},
    
	AccInput { text: OperationInfo },

    Loading { text: OperationInfo },

    ManualInput { text: OperationInfo },

	ProcessSuccess {text: OperationInfo, count: i32 },

    StatementLoader { text: OperationInfo },

    StatementSuccess {
        text: OperationInfo,
        operations: Vec<OperationRaw>
    },

    TryLater { text: OperationInfo },

}

#[derive(Serialize, Deserialize, Debug, ts_rs::TS)]
pub enum OperationInfo {
	AddContractSuccess,

    AccInput,

    AccessDenied,

    BackApiError,

    ClientApiSystemError,

	ConnectionError,

	CtrPtyNotFound,

	DuplicateContract,

    InitInfo,

    LoadingInfo,

    ManualInput,

	MissCtrptyForContract,

    SuccessRaw,

    StatementParser,

	StatementSuccess,

	SqlSyncError,

    WrongBankAcc,

    WrongFile,
    
    Nothing,
}





impl OperationStep {
	pub fn process_info(&mut self, err: &Status) {
		if let Self::TryLater { text } = self {
			match err {
				Status::ConnectProblems => *text = OperationInfo::ConnectionError,
				Status::SqlSyncError => *text = OperationInfo::SqlSyncError,
				_ => {}
			}
		}
	}
}

impl OperationStep {
	pub fn from_err(err: &Status) -> Self {
		let info: OperationInfo = match err {
			Status::ConnectProblems => OperationInfo::ConnectionError,
			Status::SqlSyncError => OperationInfo::SqlSyncError,
			Status::BackApiError => OperationInfo::BackApiError,
			_ => OperationInfo::ClientApiSystemError
		};
		Self::TryLater { text: info }
	}
}