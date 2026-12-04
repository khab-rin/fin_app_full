use crate::service::mchd::home_mchd_power::HomePowerInfo;


pub const H110: HomePowerInfo = HomePowerInfo {
    code: "H110",
    name: "Просматривать сведения о персонале",
    name_en: "View personnel records",
};
pub const H111: HomePowerInfo = HomePowerInfo {
    code: "H111",
    name: "Редактировать сведения о персонале (полный доступ)",
    name_en: "Edit personnel records (full access)",
};

pub const H210: HomePowerInfo = HomePowerInfo {
    code: "H210",
    name: "Просматривать выписки и банковские счета",
    name_en: "View bank statements and accounts",
};
pub const H211: HomePowerInfo = HomePowerInfo {
    code: "H211",
    name: "Распоряжаться банковскими счетами и подписывать платежи (полный доступ)",
    name_en: "Manage bank accounts and sign payments (full access)",
};

pub const H310: HomePowerInfo = HomePowerInfo {
    code: "H310",
    name: "Просматривать первичные документы и налоговую отчетность",
    name_en: "View primary accounting documents and tax reports",
};
pub const H311: HomePowerInfo = HomePowerInfo {
    code: "H311",
    name: "Подписывать и отправлять отчетность, акты, УПД и счета-фактуры (полный доступ)",
    name_en: "Sign and submit tax reports, certificates, universal transfer documents (UTD), and VAT invoices (full access)",
};
pub const H312: HomePowerInfo = HomePowerInfo {
    code: "H312",
    name: "Создавать и проводить бухгалтерские проводки",
    name_en: "Create and post accounting entries",
};

pub const H410: HomePowerInfo = HomePowerInfo {
    code: "H410",
    name: "Просматривать складские остатки и накладные",
    name_en: "View warehouse inventory and waybills",
};
pub const H411: HomePowerInfo = HomePowerInfo {
    code: "H411",
    name: "Управлять складом, подписывать товарно-транспортные накладные и акты приемки (полный доступ)",
    name_en: "Manage warehouse, sign bills of lading and acceptance certificates (full access)",
};

pub const H510: HomePowerInfo = HomePowerInfo {
    code: "H510",
    name: "Просматривать договоры и юридические документы",
    name_en: "View contracts and legal documents",
};
pub const H511: HomePowerInfo = HomePowerInfo {
    code: "H511",
    name: "Заключать, изменять, расторгать договоры и подписывать соглашения (полный доступ)",
    name_en: "Conclude, amend, terminate contracts and sign agreements (full access)",
};

pub const H610: HomePowerInfo = HomePowerInfo {
    code: "H610",
    name: "Просматривать журнал событий безопасности и результаты проверок контрагентов",
    name_en: "View security event logs and counterparty verification results",
};
pub const H611: HomePowerInfo = HomePowerInfo {
    code: "H611",
    name: "Управлять уровнями риска, блокировать учетные записи и согласовывать доступы (полный доступ)",
    name_en: "Manage risk levels, block accounts, and approve access permissions (full access)",
};

pub const H710: HomePowerInfo = HomePowerInfo {
    code: "H710",
    name: "Просматривать системные настройки и конфигурации",
    name_en: "View system settings and configurations",
};
pub const H711: HomePowerInfo = HomePowerInfo {
    code: "H711",
    name: "Администрировать информационные системы, управлять интеграциями и базами данных (полный доступ)",
    name_en: "Administer information systems, manage integrations and databases (full access)",
};

pub const H810: HomePowerInfo = HomePowerInfo {
    code: "H810",
    name: "Просматривать базу контрагентов, лиды и воронку продаж",
    name_en: "View counterparty database, leads, and sales pipeline",
};
pub const H811: HomePowerInfo = HomePowerInfo {
    code: "H811",
    name: "Управлять сделками, выставлять счета на оплату и согласовывать скидки (полный доступ)",
    name_en: "Manage deals, issue invoices, and approve discounts (full access)",
};

pub const H910: HomePowerInfo = HomePowerInfo {
    code: "H910",
    name: "Просматривать заявки на закупку и прайс-листы поставщиков",
    name_en: "View purchase requisitions and supplier price lists",
};
pub const H911: HomePowerInfo = HomePowerInfo {
    code: "H911",
    name: "Формировать заказы поставщикам, участвовать в тендерах и закупках (полный доступ)",
    name_en: "Create supplier purchase orders, participate in tenders and procurement (full access)",
};

pub const H1010: HomePowerInfo = HomePowerInfo {
    code: "H1010",
    name: "Просматривать маркетинговые отчеты и аналитику кампаний",
    name_en: "View marketing reports and campaign analytics",
};
pub const H1011: HomePowerInfo = HomePowerInfo {
    code: "H1011",
    name: "Управлять рекламными бюджетами, подрядчиками и маркетинговыми акциями (полный доступ)",
    name_en: "Manage advertising budgets, contractors, and marketing campaigns (full access)",
};

pub const H1110: HomePowerInfo = HomePowerInfo {
    code: "H1110",
    name: "Просматривать записи из базы данных организации",
    name_en: "View records in the organization's database",
};
pub const H1111: HomePowerInfo = HomePowerInfo {
    code: "H1111",
    name: "Создавать, редактировать, удалять, сторнировать записи в базе данных организации",
    name_en: "Create, edit, delete, and reverse records in the organization's database",
};

pub const UNKNOWN: HomePowerInfo = HomePowerInfo {
    code: "Unknown",
    name: "Неизвестное полномочие",
    name_en: "Unknown authority",
};