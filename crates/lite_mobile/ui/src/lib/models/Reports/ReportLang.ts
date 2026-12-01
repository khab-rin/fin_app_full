import type { Lang } from "../MainManager/MainManager.svelte";
import type { ReportInfo } from "../rustModels/ReportInfo";

export const reportDict: Record<Lang, Record<ReportInfo, string>> = {
	Ru: {
		"BackApiError": "Критическая ошибка на серверной части приложения...",
		"ClientServiceError": "Критическая ошибка на устройстве...",
		"ConnectionError": "Проблема соединения, попробуйте выключить ВПН",
		"DataBaseSyncSuccess": "База данных успешно синхронизирована",
		"HomeReports": "Выберите тип управленческого отчета и период",
		"FnsReports": "Выберите тип отчета в налоговую и период",
		"Loading": "Выберите функционал для работы с отчетами",
		"MissPower": "Отсутствуют полномочия для выполнения этой операции",
		"MissUser": "Отсутствуют привязанная к пользователю организация",
		"Notning": "",
		"SaveFiles": "Файлы успешно сгенерированы, сохраните их в формате xls и pdf",
		"SqlSyncSuccess": "База данных успешно сихнронизирована",
		"SqlNeedSync": "Ошибка! Требуется синхронизация базы данных",
		"WrongYear": "Был введен некоректный год",
	},
	En: {
		"BackApiError": "Critical error on the server side of the application...",
		"ClientServiceError": "Critical error on the device...",
		"ConnectionError": "Connection problem, try turning off VPN",
		"DataBaseSyncSuccess": "Database successfully synchronized",
		"HomeReports": "Select the type of management report and period",
		"FnsReports": "Select the type of tax report and period",
		"Loading": "Select functionality for working with reports",
		"MissPower": "Missing authority to perform this operation",
		"MissUser": "Missing user-associated organization",
		"Notning": "",
		"SaveFiles": "Files successfully generated, save them in xls and pdf format",
		"SqlSyncSuccess": "Database successfully synchronized",
		"SqlNeedSync": "Error! Database synchronization required",
		"WrongYear": "Incorrect year was entered",
	}
};