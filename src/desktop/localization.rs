use serde::{Deserialize, Serialize};
use std::{cell::Cell, io, path::Path};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum Language {
    #[default]
    System,
    Chinese,
    English,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub language: Language,
    pub appearance: Appearance,
}

impl Preferences {
    pub fn load(path: &Path) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|bytes| bincode::deserialize(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(self, path: &Path) -> io::Result<()> {
        use io::Write as _;
        let folder = path
            .parent()
            .ok_or_else(|| io::Error::other("missing preferences folder"))?;
        let mut file = tempfile::NamedTempFile::new_in(folder)?;
        let bytes = bincode::serialize(&self).map_err(io::Error::other)?;
        file.write_all(&bytes)?;
        file.as_file().sync_all()?;
        file.persist(path)?;
        Ok(())
    }
}

thread_local! {
    static ENGLISH: Cell<bool> = const { Cell::new(true) };
}

fn system_english(tags: impl IntoIterator<Item = impl AsRef<str>>) -> bool {
    for tag in tags {
        let tag = tag.as_ref();
        if let Some(base) = tag.split(['-', '_']).next() {
            if base.eq_ignore_ascii_case("zh") {
                return false;
            }
            if base.eq_ignore_ascii_case("en") {
                return true;
            }
        }
    }
    true
}

pub fn activate(language: Language) {
    let english = match language {
        Language::English => true,
        Language::Chinese => false,
        Language::System => {
            if cfg!(feature = "desktop-visual")
                && let Ok(tags) = std::env::var("MESH_FORUM_TEST_LANGUAGES")
            {
                system_english(tags.split(','))
            } else {
                let languages = objc2_foundation::NSLocale::preferredLanguages();
                system_english(languages.iter().map(|language| language.to_string()))
            }
        }
    };
    ENGLISH.set(english);
}

pub fn is_english() -> bool {
    ENGLISH.get()
}

pub fn tr(english: &str) -> &str {
    if is_english() {
        english
    } else {
        chinese(english)
    }
}

fn chinese(english: &str) -> &str {
    match english {
        "Post title" => "帖子标题",
        "Write your post" => "写下你的帖子",
        "Display name" => "显示名称",
        "Password" => "密码",
        "Post count" => "篇数",
        "Size (MiB)" => "容量（MiB）",
        "Idle days" => "闲置天数",
        "Account restored" => "账号已恢复",
        "Signed in. Your draft is ready." => "已登录，可以发布草稿",
        "Saved and shared" => "已保存并共享",
        "Saved on this device" => "已保存到本机",
        "Bookmark removed" => "已取消书签",
        "Published on this device" => "已发布到本机",
        "Post withdrawn" => "已撤回",
        "Loading posts…" => "正在加载帖子…",
        "Reading storage usage…" => "正在读取存储用量…",
        "Downloading and verifying post…" => "正在下载并校验正文…",
        "Publishing post…" => "正在保存帖子…",
        "Invalid attachment filename" => "附件文件名无效",
        "Updating bookmark…" => "正在更新书签…",
        "Back up account" => "备份账号",
        "Restore from backup" => "从备份恢复",
        "Encrypted identity file" => "加密身份文件",
        "Keep publishing and editing as the same author on another device. You’ll need the password used when the backup was created." => {
            "换设备后可用原账号继续发帖和编辑。恢复时需要备份生成时的账号密码。"
        }
        "Posts, bookmarks, and attachments stay on the original device." => {
            "帖子、书签和附件留在原设备。"
        }
        "Choose save location" => "选择保存位置",
        "Backup file" => "备份文件",
        "No file selected" => "尚未选择文件",
        "Change file" => "更换文件",
        "Choose backup file" => "选择备份文件",
        "Password used when the backup was created" => "备份生成时的账号密码",
        "Restore account" => "恢复账号",
        "Back to account" => "返回账号",
        "Restoring…" => "正在恢复…",
        "Unlocking account…" => "正在解锁账号…",
        "Choose account backup" => "选择账号备份",
        "Couldn’t open the file picker. Try again." => "无法打开文件选择器，请重试。",
        "Saving account backup…" => "正在保存账号备份…",
        "Encrypted account backup saved" => "加密账号备份已保存",
        "Couldn’t open the save dialog. Try again." => "无法打开保存面板，请重试。",
        "Signing out…" => "正在退出账号…",
        "Choose attachment" => "选择附件",
        "Downloading attachment…" => "正在下载附件…",
        "Attachment downloaded" => "附件已下载",
        "Checking nearby devices…" => "正在检测节点…",
        "Updating sharing…" => "正在更新上传设置…",
        "Sharing resumed" => "上传已恢复",
        "New post" => "写帖子",
        "Board" => "版面",
        "My posts" => "我的帖子",
        "Bookmarks" => "书签",
        "Devices" => "节点",
        "Storage" => "存储",
        "Account" => "账号",
        "Edit post" => "编辑帖子",
        "Close" => "关闭",
        "Sign in when you’re ready to publish." => "发布时登录。",
        "Enter a post title" => "请填写帖子标题",
        "Write" => "撰写",
        "Preview" => "预览",
        "Enter the post body" => "请填写帖子正文",
        "Add attachment" => "添加附件",
        "Remove attachment" => "移除附件",
        "Publish" => "发布",
        "Nearby devices" => "附近节点",
        "Discovering nearby devices on your local network" => "正在自动发现同一局域网内的设备",
        "Resume sharing" => "恢复上传",
        "Pause sharing" => "暂停上传",
        "Check connections" => "检测连接",
        "Reachable" => "最近检测可达",
        "Reachable · Sharing paused" => "可达 · 已暂停上传",
        "Unreachable" => "未连通",
        "Encrypted copy of your author identity" => "本机发帖身份的加密副本",
        "Sign out" => "退出登录",
        "Sign in" => "登录",
        "Create account" => "创建账号",
        "Read and bookmark as a guest. Sign in to publish." => {
            "发布帖子需要登录。浏览和收藏无需账号。"
        }
        "Back to draft" => "返回草稿",
        "Keep using your existing author identity" => "在此设备继续使用原来的发帖身份",
        "Verified download progress" => "已校验下载进度",
        "Storage and cache" => "存储与缓存",
        "Offline bookmarks" => "离线书签",
        "Browsing cache" => "浏览缓存",
        "Partial downloads" => "下载暂存",
        "Downloading" => "下载中",
        "Automatic cleanup" => "自动清理",
        "These settings apply to the browsing cache." => "这里的设置只影响浏览缓存。",
        "Save settings" => "保存设置",
        "Enter a valid non-negative whole number" => "请输入有效的非负整数",
        "Updating cache…" => "正在更新缓存…",
        "More actions" => "更多操作",
        "Post bookmark" => "帖子书签",
        "Save bookmark" => "保存到书签",
        "Withdraw post" => "撤回帖子",
        "Save and share" => "保存并共享",
        "Save locally" => "仅本地保存",
        "Remove bookmark" => "取消书签",
        "Edit" => "编辑",
        "Withdraw this post?" => "撤回这篇帖子？",
        "Devices that receive the withdrawal will remove this post." => {
            "收到撤回通知的设备会移除这篇帖子。"
        }
        "Cancel" => "取消",
        "Withdraw" => "撤回",
        "Withdrawing post…" => "正在撤回…",
        "Refresh" => "刷新",
        "Previous page" => "上一页",
        "Next page" => "下一页",
        "Missing revision" => "缺少中间版本",
        "Revision conflict" => "版本有冲突",
        "Nearby posts" => "附近帖子",
        "Offline index · Source unconfirmed" => "离线索引 · 来源待确认",
        "Legacy author" => "旧版作者",
        "Loading…" => "正在加载…",
        "Your bookmarks will appear here." => "收藏的帖子会出现在这里。",
        "Posts you publish will appear here." => "你发布的帖子会出现在这里。",
        "No nearby posts yet. Updates appear as devices are discovered." => {
            "暂无附近帖子。发现设备后会自动更新。"
        }
        "Back to list" => "返回列表",
        "Open latest revision" => "查看新版本",
        "Download" => "下载",
        "Download attachment" => "下载附件",
        "Save offline" => "离线保存",
        "Save attachment offline" => "离线保存附件",
        "Saving attachment…" => "正在保存附件…",
        "Attachment saved offline" => "附件已离线保存",
        "Opening…" => "正在打开…",
        "Select a post to read" => "选择一篇帖子阅读",
        "Settings" => "设置",
        "Appearance and language" => "外观与语言",
        "App language" => "界面语言",
        "System" => "跟随系统",
        "Light" => "浅色",
        "Dark" => "深色",
        "Theme" => "主题",
        "Find posts" => "查找帖子",
        "Search title, author, or body" => "搜索标题、作者或正文",
        "Searches only posts and cache on this device." => "只搜索本机的帖子与缓存。",
        "No matching posts on this device." => "没有找到匹配的本机帖子。",
        "Enter a search term to get started." => "输入关键词开始搜索。",
        "Searching…" => "正在搜索…",
        "Couldn’t open the post. Make sure a nearby device is online and try again." => {
            "未能读取帖子。请确认附近设备在线，然后重试。"
        }
        "Couldn’t download the attachment. Make sure a nearby device is online and try again." => {
            "未能下载附件。请确认附近设备在线，然后重试。"
        }
        "Verification failed. Try again." => "下载校验失败，请重试。",
        "Retry" => "重试",
        "Available offline" => "可离线阅读",
        "Cached on this device" => "已缓存在本机",
        "The local copy was cleared. Trying to download it from a nearby device." => {
            "本机副本已清理。将尝试从附近设备重新下载。"
        }
        "Wrong password or damaged account file" => "密码错误或账号文件已损坏",
        "This device already has an account" => "设备上已有账号",
        "Unsupported account format" => "账号格式不受支持",
        "Password is too long" => "密码过长",
        "The post has no signed author identity" => "帖子缺少已签名的作者账号",
        "Couldn’t save your preferences." => "无法保存偏好设置。",
        "Device" => "设备",
        "posts" => "篇",
        "Maximum cached posts" => "最多缓存篇数",
        "Cache size" => "缓存容量",
        "Days before idle cleanup" => "闲置回收天数",
        "Clear cache" => "清理缓存",
        "Source unconfirmed" => "来源待确认",
        "A file with that name already exists. Choose a different location." => {
            "保存位置已有同名文件，请另选位置。"
        }
        "Couldn’t complete the operation. Try again." => "操作未完成，请重试。",
        "The local copy was cleared. Try downloading it again from a nearby device." => {
            "本机副本已清理。可从在线附近设备重新下载。"
        }
        "Viewing a temporary copy" => "正在查看临时副本",
        "Sign in before publishing or editing posts" => "请先登录再发布或修改帖子",
        "Sign in before backing up your account" => "请先登录再备份账号",
        "Enter a valid name and a password with at least 8 characters" => {
            "请输入有效的名字和至少 8 个字符的密码"
        }
        "Invalid account data" => "账号数据无效",
        "The post title or body exceeds its limit." => "帖子标题或正文超出限制。",
        "Mesh Forum doesn’t have permission to read or save this file." => {
            "应用没有权限读取或保存这个文件。"
        }
        "Data and connections" => "数据与连接",
        "Done" => "完成",
        "Close search" => "关闭搜索",
        "Simplified Chinese" => "简体中文",
        "Sharing is paused" => "上传已暂停",
        "Sharing status: paused" => "已暂停上传",
        _ => english,
    }
}

pub fn removed_cache_message(count: usize) -> String {
    if is_english() {
        format!("Removed {count} cached posts")
    } else {
        format!("已清理 {count} 篇浏览缓存")
    }
}

pub fn page_number(page: u16) -> String {
    if is_english() {
        format!("Page {page}")
    } else {
        format!("第 {page} 页")
    }
}

pub fn user_error(error: &io::Error) -> String {
    let message = error.to_string();
    if chinese(&message) != message {
        return message;
    }
    match (error.kind(), message.as_str()) {
        (io::ErrorKind::InvalidInput, "invalid post size or title") => {
            "The post title or body exceeds its limit."
        }
        (io::ErrorKind::PermissionDenied, _) => {
            "Mesh Forum doesn’t have permission to read or save this file."
        }
        _ => "Couldn’t complete the operation. Try again.",
    }
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_uses_first_supported_language_and_falls_back_to_english() {
        assert!(!system_english(["fr-FR", "zh-Hans-CN", "en-US"]));
        assert!(system_english(["en-GB", "zh-CN"]));
        assert!(system_english(["de-DE"]));
        assert!(system_english(std::iter::empty::<&str>()));
        assert!(!system_english(["ZH_tw"]));
    }

    #[test]
    fn english_is_the_source_for_translations_and_unlisted_messages() {
        activate(Language::Chinese);
        assert_eq!(tr("New post"), "写帖子");
        assert_eq!(tr("Unlisted message"), "Unlisted message");

        let invalid_post =
            io::Error::new(io::ErrorKind::InvalidInput, "invalid post size or title");
        let message = user_error(&invalid_post);
        assert_eq!(tr(&message), "帖子标题或正文超出限制。");

        activate(Language::English);
        assert_eq!(tr("New post"), "New post");
        assert_eq!(tr(&message), "The post title or body exceeds its limit.");
    }

    #[test]
    fn preferences_round_trip_and_invalid_file_uses_system_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("desktop-preferences");
        Preferences {
            language: Language::English,
            appearance: Appearance::Dark,
        }
        .save(&path)
        .unwrap();
        let settings = Preferences::load(&path);
        assert_eq!(settings.language, Language::English);
        assert_eq!(settings.appearance, Appearance::Dark);
        std::fs::write(&path, b"invalid").unwrap();
        assert_eq!(Preferences::load(&path).language, Language::System);
    }
}
