import type { Lang } from "../MainManager/MainManager.svelte";
import type { DatabaseInfo } from "../rustModels/DatabaseInfo";

export const dbDict: Record<Lang, Record<DatabaseInfo, string>> = {
	Ru: {
		"AccessDenied": "У вас недостаточно прав для доступа к этому разделу",
		"BackApiError": "Критическая ошибка на серверной части приложения...",
		"ClientServiceError": "Критическая ошибка на устройстве...",
		"ConnectionError": "Проблема соединения, попробуйте выключить ВПН",
		"DataBaseSyncSuccess": "База данных успешно синхронизирована",
		"Loading": "Выберите функционал для работы с базой данных",
		"MissPower": "Отсутствуют полномочия для выполнения этой операции",
		"MissUser": "Отсутствуют привязанная к пользователю организация",
		"Nothing": "",
		"SqlSyncSuccess": "База данных успешно сихнронизирована",
		"SqlNeedSync": "Ошибка! Требуется синхронизация базы данных"
	},
	En: {
		"AccessDenied": "You do not have sufficient permissions to access this section",
		"BackApiError": "Critical error on the server side of the application...",
		"ClientServiceError": "Critical error on the device...",
		"ConnectionError": "Connection problem, try turning off VPN",
		"DataBaseSyncSuccess": "Database successfully synchronized",
		"Loading": "Select functionality for working with the database",
		"MissPower": "Missing authority to perform this operation",
		"MissUser": "Missing user-associated organization",
		"Nothing": "",
		"SqlSyncSuccess": "Database successfully synchronized",
		"SqlNeedSync": "Error! Database synchronization required"
	}
};