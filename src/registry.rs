
use std::ptr::{null, null_mut};

use windows_sys::Win32::System::Registry::{
    RegCloseKey,
    RegCreateKeyExW,
    RegDeleteKeyW,
    RegDeleteValueW,
    RegEnumKeyExW,
    RegEnumValueW,
    RegOpenKeyExW,
    RegQueryValueExW,
    RegRenameKey,
    RegSetValueExW,
    HKEY,
    HKEY_CLASSES_ROOT,
    HKEY_CURRENT_CONFIG,
    HKEY_CURRENT_USER,
    HKEY_LOCAL_MACHINE,
    HKEY_USERS,
    KEY_READ,
    KEY_WRITE,
    REG_BINARY,
    REG_DWORD,
    REG_DWORD_BIG_ENDIAN,
    REG_EXPAND_SZ,
    REG_LINK,
    REG_MULTI_SZ,
    REG_NONE,
    REG_OPTION_NON_VOLATILE,
    REG_QWORD,
    REG_SZ,
};

const ERROR_FILE_NOT_FOUND: u32 = 2;
const ERROR_NO_MORE_ITEMS: u32 = 259;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hive {
    ClassesRoot,
    CurrentUser,
    LocalMachine,
    Users,
    CurrentConfig,
}

impl Hive {
    pub const ALL: [Hive; 5] = [
        Hive::ClassesRoot,
        Hive::CurrentUser,
        Hive::LocalMachine,
        Hive::Users,
        Hive::CurrentConfig,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Hive::ClassesRoot => "HKEY_CLASSES_ROOT",
            Hive::CurrentUser => "HKEY_CURRENT_USER",
            Hive::LocalMachine => "HKEY_LOCAL_MACHINE",
            Hive::Users => "HKEY_USERS",
            Hive::CurrentConfig => "HKEY_CURRENT_CONFIG",
        }
    }

    fn raw(self) -> HKEY {
        match self {
            Hive::ClassesRoot => HKEY_CLASSES_ROOT,
            Hive::CurrentUser => HKEY_CURRENT_USER,
            Hive::LocalMachine => HKEY_LOCAL_MACHINE,
            Hive::Users => HKEY_USERS,
            Hive::CurrentConfig => HKEY_CURRENT_CONFIG,
        }
    }
}

#[derive(Clone, Debug)]
pub struct RegistryValue {
    pub name: String,
    pub kind: String,
    pub data: String,

    // Исходный тип и байты нужны для точного редактирования.
    pub value_type: u32,
    pub raw_data: Vec<u8>,
}

pub struct RegistryReader;

impl RegistryReader {
    fn open_key(&self, hive: Hive, path: &str) -> Result<HKEY, String> {
        let wide_path: Vec<u16> =
            path.encode_utf16().chain(Some(0)).collect();

        let mut key: HKEY = null_mut();

        let status = unsafe {
            RegOpenKeyExW(
                hive.raw(),
                if path.is_empty() {
                    null()
                } else {
                    wide_path.as_ptr()
                },
                0,
                KEY_READ,
                &mut key,
            )
        };

        if status != 0 {
            return Err(format!("RegOpenKeyExW error: {status}"));
        }

        Ok(key)
    }

    fn open_key_for_write(
        &self,
        hive: Hive,
        path: &str,
    ) -> Result<HKEY, String> {
        let wide_path: Vec<u16> =
            path.encode_utf16().chain(Some(0)).collect();

        let mut key: HKEY = null_mut();

        let status = unsafe {
            RegOpenKeyExW(
                hive.raw(),
                if path.is_empty() {
                    null()
                } else {
                    wide_path.as_ptr()
                },
                0,
                KEY_READ | KEY_WRITE,
                &mut key,
            )
        };

        if status != 0 {
            return Err(format!("Cannot open key for writing: {status}"));
        }

        Ok(key)
    }

    fn validate_key_name(name: &str) -> Result<&str, String> {
        let name = name.trim();

        if name.is_empty() {
            return Err("Key name cannot be empty.".into());
        }

        if name.contains('\\') || name.contains('/') {
            return Err("Key name cannot contain path separators.".into());
        }

        if name.contains('\0') {
            return Err("Key name contains an invalid character.".into());
        }

        if name == "." || name == ".." {
            return Err("Invalid key name.".into());
        }

        Ok(name)
    }

    fn validate_value_name(name: &str) -> Result<(), String> {
        if name.contains('\0') {
            return Err("Value name contains an invalid character.".into());
        }

        Ok(())
    }

    /// Создаёт подраздел.
    pub fn create_subkey(
        &self,
        hive: Hive,
        parent_path: &str,
        name: &str,
    ) -> Result<(), String> {
        let name = Self::validate_key_name(name)?;
        let parent = self.open_key_for_write(hive, parent_path)?;

        let wide_name: Vec<u16> =
            name.encode_utf16().chain(Some(0)).collect();

        let mut new_key: HKEY = null_mut();
        let mut disposition = 0u32;

        let status = unsafe {
            RegCreateKeyExW(
                parent,
                wide_name.as_ptr(),
                0,
                null(),
                REG_OPTION_NON_VOLATILE,
                KEY_READ | KEY_WRITE,
                null(),
                &mut new_key,
                &mut disposition,
            )
        };

        unsafe {
            if !new_key.is_null() {
                RegCloseKey(new_key);
            }
            RegCloseKey(parent);
        }

        if status != 0 {
            return Err(format!("RegCreateKeyExW error: {status}"));
        }

        Ok(())
    }

    /// Удаляет только пустой подраздел.
    ///
    /// Если внутри есть другие подразделы, Windows отклонит операцию.
    pub fn delete_subkey(
        &self,
        hive: Hive,
        parent_path: &str,
        name: &str,
    ) -> Result<(), String> {
        let name = Self::validate_key_name(name)?;
        let parent = self.open_key_for_write(hive, parent_path)?;

        let wide_name: Vec<u16> =
            name.encode_utf16().chain(Some(0)).collect();

        let status = unsafe {
            RegDeleteKeyW(parent, wide_name.as_ptr())
        };

        unsafe {
            RegCloseKey(parent);
        }

        if status != 0 {
            return Err(format!(
                "RegDeleteKeyW error: {status}. \
                 The key may contain subkeys or access may be denied."
            ));
        }

        Ok(())
    }

    /// Переименовывает подраздел.
    pub fn rename_subkey(
        &self,
        hive: Hive,
        parent_path: &str,
        old_name: &str,
        new_name: &str,
    ) -> Result<(), String> {
        let old_name = Self::validate_key_name(old_name)?;
        let new_name = Self::validate_key_name(new_name)?;

        if old_name.eq_ignore_ascii_case(new_name) {
            return Ok(());
        }

        let parent = self.open_key_for_write(hive, parent_path)?;

        let wide_old: Vec<u16> =
            old_name.encode_utf16().chain(Some(0)).collect();

        let wide_new: Vec<u16> =
            new_name.encode_utf16().chain(Some(0)).collect();

        let status = unsafe {
            RegRenameKey(
                parent,
                wide_old.as_ptr(),
                wide_new.as_ptr(),
            )
        };

        unsafe {
            RegCloseKey(parent);
        }

        if status != 0 {
            return Err(format!("RegRenameKey error: {status}"));
        }

        Ok(())
    }

    /// Создаёт или перезаписывает значение с указанным типом и байтами.
    pub fn set_value_raw(
        &self,
        hive: Hive,
        path: &str,
        name: &str,
        value_type: u32,
        data: &[u8],
    ) -> Result<(), String> {
        Self::validate_value_name(name)?;

        let key = self.open_key_for_write(hive, path)?;

        let wide_name: Vec<u16> =
            name.encode_utf16().chain(Some(0)).collect();

        let data_len = u32::try_from(data.len())
            .map_err(|_| "Value data is too large.".to_string())?;

        let data_ptr = if data.is_empty() {
            null()
        } else {
            data.as_ptr()
        };

        let status = unsafe {
            RegSetValueExW(
                key,
                wide_name.as_ptr(),
                0,
                value_type,
                data_ptr,
                data_len,
            )
        };

        unsafe {
            RegCloseKey(key);
        }

        if status != 0 {
            return Err(format!("RegSetValueExW error: {status}"));
        }

        Ok(())
    }

    /// Создаёт или изменяет REG_SZ.
    pub fn set_string(
        &self,
        hive: Hive,
        path: &str,
        name: &str,
        value: &str,
    ) -> Result<(), String> {
        let mut data: Vec<u8> = value
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();

        data.extend_from_slice(&[0, 0]);

        self.set_value_raw(hive, path, name, REG_SZ, &data)
    }

    /// Создаёт или изменяет REG_EXPAND_SZ.
    pub fn set_expand_string(
        &self,
        hive: Hive,
        path: &str,
        name: &str,
        value: &str,
    ) -> Result<(), String> {
        let mut data: Vec<u8> = value
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();

        data.extend_from_slice(&[0, 0]);

        self.set_value_raw(hive, path, name, REG_EXPAND_SZ, &data)
    }

    /// Создаёт или изменяет REG_DWORD.
    pub fn set_dword(
        &self,
        hive: Hive,
        path: &str,
        name: &str,
        value: u32,
    ) -> Result<(), String> {
        self.set_value_raw(
            hive,
            path,
            name,
            REG_DWORD,
            &value.to_le_bytes(),
        )
    }

    /// Создаёт или изменяет REG_QWORD.
    pub fn set_qword(
        &self,
        hive: Hive,
        path: &str,
        name: &str,
        value: u64,
    ) -> Result<(), String> {
        self.set_value_raw(
            hive,
            path,
            name,
            REG_QWORD,
            &value.to_le_bytes(),
        )
    }

    /// Создаёт или изменяет REG_BINARY.
    pub fn set_binary(
        &self,
        hive: Hive,
        path: &str,
        name: &str,
        data: &[u8],
    ) -> Result<(), String> {
        self.set_value_raw(hive, path, name, REG_BINARY, data)
    }

    /// Создаёт или изменяет REG_MULTI_SZ.
    pub fn set_multi_string(
        &self,
        hive: Hive,
        path: &str,
        name: &str,
        items: &[String],
    ) -> Result<(), String> {
        if items.iter().any(|item| item.contains('\0')) {
            return Err("MULTI_SZ items cannot contain null characters.".into());
        }

        let mut words = Vec::<u16>::new();

        for item in items {
            words.extend(item.encode_utf16());
            words.push(0);
        }

        // Двойной завершающий нуль.
        words.push(0);

        // Пустой список также должен содержать два нуля.
        if words.len() == 1 {
            words.push(0);
        }

        let data: Vec<u8> = words
            .into_iter()
            .flat_map(u16::to_le_bytes)
            .collect();

        self.set_value_raw(hive, path, name, REG_MULTI_SZ, &data)
    }

    /// Удаляет значение.
    pub fn delete_value(
        &self,
        hive: Hive,
        path: &str,
        name: &str,
    ) -> Result<(), String> {
        Self::validate_value_name(name)?;

        let key = self.open_key_for_write(hive, path)?;

        let wide_name: Vec<u16> =
            name.encode_utf16().chain(Some(0)).collect();

        let status = unsafe {
            RegDeleteValueW(key, wide_name.as_ptr())
        };

        unsafe {
            RegCloseKey(key);
        }

        if status != 0 {
            return Err(format!("RegDeleteValueW error: {status}"));
        }

        Ok(())
    }

    /// Переименовывает значение, сохраняя исходный тип и байты.
    ///
    /// Если целевое имя уже существует, операция отменяется.
    pub fn rename_value(
        &self,
        hive: Hive,
        path: &str,
        old_name: &str,
        new_name: &str,
    ) -> Result<(), String> {
        Self::validate_value_name(old_name)?;
        Self::validate_value_name(new_name)?;

        if old_name == new_name {
            return Ok(());
        }

        let (value_type, data) =
            self.read_raw_value(hive, path, old_name)?;

        match self.read_raw_value(hive, path, new_name) {
            Ok(_) => {
                return Err("A value with the new name already exists.".into());
            }
            Err(_) => {
                // Продолжаем: целевое значение не найдено.
            }
        }

        self.set_value_raw(
            hive,
            path,
            new_name,
            value_type,
            &data,
        )?;

        if let Err(err) = self.delete_value(hive, path, old_name) {
            // Если удалить старое значение не удалось, пытаемся
            // убрать созданную копию, чтобы не оставить дубликат.
            let _ = self.delete_value(hive, path, new_name);
            return Err(format!(
                "New value was written, but the old value could not be deleted: {err}"
            ));
        }

        Ok(())
    }

    fn read_raw_value(
        &self,
        hive: Hive,
        path: &str,
        name: &str,
    ) -> Result<(u32, Vec<u8>), String> {
        Self::validate_value_name(name)?;

        let key = self.open_key(hive, path)?;

        let wide_name: Vec<u16> =
            name.encode_utf16().chain(Some(0)).collect();

        let mut value_type = 0u32;
        let mut data_len = 0u32;

        let status = unsafe {
            RegQueryValueExW(
                key,
                wide_name.as_ptr(),
                null_mut(),
                &mut value_type,
                null_mut(),
                &mut data_len,
            )
        };

        if status != 0 && status != 234 {
            unsafe {
                RegCloseKey(key);
            }
            return Err(format!("RegQueryValueExW error: {status}"));
        }

        let mut data = vec![0u8; data_len as usize];
        let mut actual_len = data_len;

        let data_ptr = if data.is_empty() {
            null_mut()
        } else {
            data.as_mut_ptr()
        };

        let status = unsafe {
            RegQueryValueExW(
                key,
                wide_name.as_ptr(),
                null_mut(),
                &mut value_type,
                data_ptr,
                &mut actual_len,
            )
        };

        unsafe {
            RegCloseKey(key);
        }

        if status != 0 {
            return Err(format!("Registry read error: {status}"));
        }

        data.truncate(actual_len as usize);

        Ok((value_type, data))
    }

    pub fn subkeys(
        &self,
        hive: Hive,
        path: &str,
    ) -> Result<Vec<String>, String> {
        let key = self.open_key(hive, path)?;
        let mut entries = Vec::new();
        let mut index = 0u32;

        loop {
            let mut name = vec![0u16; 32768];
            let mut name_len = name.len() as u32;

            let status = unsafe {
                RegEnumKeyExW(
                    key,
                    index,
                    name.as_mut_ptr(),
                    &mut name_len,
                    null_mut(),
                    null_mut(),
                    null_mut(),
                    null_mut(),
                )
            };

            if status == ERROR_NO_MORE_ITEMS {
                break;
            }

            if status != 0 {
                unsafe {
                    RegCloseKey(key);
                }
                return Err(format!("RegEnumKeyExW error: {status}"));
            }

            name.truncate(name_len as usize);
            entries.push(String::from_utf16_lossy(&name));

            index += 1;
        }

        unsafe {
            RegCloseKey(key);
        }

        entries.sort_by_key(|s| s.to_lowercase());

        Ok(entries)
    }

    pub fn values(
        &self,
        hive: Hive,
        path: &str,
    ) -> Result<Vec<RegistryValue>, String> {
        let key = self.open_key(hive, path)?;
        let mut values = Vec::new();
        let mut index = 0u32;

        loop {
            let mut name_buf = vec![0u16; 32768];
            let mut name_len = name_buf.len() as u32;
            let mut value_type = 0u32;

            let status = unsafe {
                RegEnumValueW(
                    key,
                    index,
                    name_buf.as_mut_ptr(),
                    &mut name_len,
                    null_mut(),
                    &mut value_type,
                    null_mut(),
                    null_mut(),
                )
            };

            if status == ERROR_NO_MORE_ITEMS {
                break;
            }

            if status != 0 {
                unsafe {
                    RegCloseKey(key);
                }
                return Err(format!("RegEnumValueW error: {status}"));
            }

            name_buf.truncate(name_len as usize);

            let name = String::from_utf16_lossy(&name_buf);

            let wide_name: Vec<u16> =
                name.encode_utf16().chain(Some(0)).collect();

            let mut data_len = 0u32;

            let status = unsafe {
                RegQueryValueExW(
                    key,
                    wide_name.as_ptr(),
                    null_mut(),
                    &mut value_type,
                    null_mut(),
                    &mut data_len,
                )
            };

            if status != 0 && status != 234 {
                unsafe {
                    RegCloseKey(key);
                }
                return Err(format!("RegQueryValueExW error: {status}"));
            }

            let mut data = vec![0u8; data_len as usize];
            let mut actual_len = data_len;

            let data_ptr = if data.is_empty() {
                null_mut()
            } else {
                data.as_mut_ptr()
            };

            let status = unsafe {
                RegQueryValueExW(
                    key,
                    wide_name.as_ptr(),
                    null_mut(),
                    &mut value_type,
                    data_ptr,
                    &mut actual_len,
                )
            };

            if status != 0 {
                unsafe {
                    RegCloseKey(key);
                }
                return Err(format!("Registry read error: {status}"));
            }

            data.truncate(actual_len as usize);

            values.push(RegistryValue {
                name,
                kind: value_type_name(value_type).to_string(),
                data: format_value_data(value_type, &data),
                value_type,
                raw_data: data,
            });

            index += 1;
        }

        unsafe {
            RegCloseKey(key);
        }

        values.sort_by_key(|v| v.name.to_lowercase());

        Ok(values)
    }
}

fn value_type_name(value_type: u32) -> &'static str {
    match value_type {
        REG_NONE => "REG_NONE",
        REG_SZ => "REG_SZ",
        REG_EXPAND_SZ => "REG_EXPAND_SZ",
        REG_BINARY => "REG_BINARY",
        REG_DWORD => "REG_DWORD",
        REG_DWORD_BIG_ENDIAN => "REG_DWORD_BIG_ENDIAN",
        REG_LINK => "REG_LINK",
        REG_MULTI_SZ => "REG_MULTI_SZ",
        REG_QWORD => "REG_QWORD",
        _ => "UNKNOWN",
    }
}

fn format_value_data(value_type: u32, bytes: &[u8]) -> String {
    match value_type {
        REG_SZ | REG_EXPAND_SZ | REG_LINK => {
            let words: Vec<u16> = bytes
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .take_while(|&c| c != 0)
                .collect();

            String::from_utf16_lossy(&words)
        }

        REG_MULTI_SZ => {
            let words: Vec<u16> = bytes
                .chunks_exact(2)
                .map(|c| u16::from_le_bytes([c[0], c[1]]))
                .collect();

            String::from_utf16_lossy(&words)
                .trim_matches('\0')
                .replace('\0', " | ")
        }

        REG_DWORD if bytes.len() >= 4 => {
            let value = u32::from_le_bytes(
                bytes[0..4].try_into().unwrap(),
            );
            format!("0x{value:08X} ({value})")
        }

        REG_DWORD_BIG_ENDIAN if bytes.len() >= 4 => {
            let value = u32::from_be_bytes(
                bytes[0..4].try_into().unwrap(),
            );
            format!("0x{value:08X}")
        }

        REG_QWORD if bytes.len() >= 8 => {
            let value = u64::from_le_bytes(
                bytes[0..8].try_into().unwrap(),
            );
            format!("0x{value:016X} ({value})")
        }

        _ => {
            if bytes.is_empty() {
                "(empty)".to_string()
            } else {
                bytes.iter()
                    .map(|b| format!("{b:02X}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            }
        }
    }
}

/// Преобразует шестнадцатеричную строку в бинарные данные.
///
/// Разрешены пробелы, переносы строк и дефисы.
pub fn parse_hex_data(input: &str) -> Result<Vec<u8>, String> {
    let cleaned: String = input
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .collect();

    if cleaned.len() % 2 != 0 {
        return Err("Hex data must contain pairs of digits.".into());
    }

    let mut result = Vec::with_capacity(cleaned.len() / 2);

    for pair in cleaned.as_bytes().chunks_exact(2) {
        let pair = std::str::from_utf8(pair)
            .map_err(|_| "Invalid hex data.".to_string())?;

        let byte = u8::from_str_radix(pair, 16)
            .map_err(|_| format!("Invalid hex byte: {pair}"))?;

        result.push(byte);
    }

    Ok(result)
}

/// Разбирает DWORD/QWORD: десятичное число или значение с префиксом 0x.
pub fn parse_integer(input: &str) -> Result<u64, String> {
    let input = input.trim();

    if let Some(hex) = input.strip_prefix("0x")
        .or_else(|| input.strip_prefix("0X"))
    {
        u64::from_str_radix(hex, 16)
            .map_err(|_| "Invalid hexadecimal number.".into())
    } else {
        input.parse::<u64>()
            .map_err(|_| "Invalid decimal number.".into())
    }
}
