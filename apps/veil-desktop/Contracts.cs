using System;
using System.IO;
using System.Linq;
using System.Text.Json;
using System.Text.Json.Serialization;
using System.Text.RegularExpressions;

namespace Veil;

internal sealed record Reading(string Field, string Source, string Freshness, string Status, string? Value)
{
    public bool Environment => Field.StartsWith("sleep.", StringComparison.Ordinal)
        || Field.StartsWith("security.", StringComparison.Ordinal)
        || Field.StartsWith("feature.", StringComparison.Ordinal)
        || Field is "updates.settings_health" or "updates.reboot_required" or "hypervisor.present" or "windows.build" or "cpu.firmware_virtualization_reported";

    public string Group => Field switch
    {
        "network.interface" or "ipv4.interfaces" or "ipv6.interfaces" => "网络",
        "display.monitors" or "pnp.display" or "pnp.media" => "显示与多媒体",
        "storage.logical_drives" or "pnp.diskdrive" => "存储",
        "pnp.usb" or "pnp.bluetooth" or "pnp.battery" => "外设与电池",
        _ when Field.StartsWith("security.", StringComparison.Ordinal) => "安全能力与运行状态",
        _ when Field.StartsWith("feature.", StringComparison.Ordinal) => "Windows 可选功能",
        "sleep.s3" or "sleep.s4" or "sleep.modern_standby" => "电源能力",
        _ => "系统"
    };

    public bool NeedsAttention => Status != "Present" || Value is "Poor" or "Snoozed" || (Field == "updates.reboot_required" && Value == "true");

    public string Label => Field switch
    {
        "cpu.logical_active" => "活动逻辑处理器",
        "memory.installed_kib" => "已安装内存",
        "firmware.type" => "固件类型",
        "storage.logical_drives" => "逻辑驱动器",
        "display.monitors" => "显示器",
        "ipv4.interfaces" => "IPv4 接口",
        "ipv6.interfaces" => "IPv6 接口",
        "network.interface" => "网络接口",
        "pnp.diskdrive" => "磁盘设备",
        "pnp.display" => "显示适配器",
        "pnp.usb" => "USB 类设备",
        "pnp.bluetooth" => "蓝牙类设备",
        "pnp.media" => "多媒体设备",
        "pnp.battery" => "电池类设备",
        "hypervisor.present" => "检测到虚拟机监控程序",
        "updates.reboot_required" => "Windows 更新需重启",
        "security.tpm_version" => "TPM 版本",
        "security.secure_boot_available" => "安全启动能力可用",
        "security.firewall_health" => "防火墙健康状态",
        "security.antivirus_health" => "病毒防护健康状态",
        "security.uac_health" => "用户帐户控制健康状态",
        "updates.settings_health" => "自动更新设置健康状态",
        "security.vbs" => "基于虚拟化的安全性",
        "security.memory_integrity_running" => "内存完整性正在运行",
        "security.dma_protection_available" => "DMA 保护可用",
        "security.code_integrity_policy" => "代码完整性策略",
        "feature.hyper_v" => "Hyper-V 功能",
        "feature.wsl" => "适用于 Linux 的 Windows 子系统",
        "feature.virtual_machine_platform" => "虚拟机平台",
        "windows.build" => "Windows 内部版本",
        "sleep.s3" => "S3 睡眠支持",
        "sleep.s4" => "S4 休眠支持",
        "sleep.modern_standby" => "现代待机支持",
        "cpu.firmware_virtualization_reported" => "固件虚拟化报告值",
        _ => Field
    };

    public string Display => Status != "Present" ? Status switch
    {
        "AccessDenied" => "未知 · 权限不足",
        "Failed" => "未知 · 采集失败",
        "Missing" => "未知 · 数据缺失",
        "Invalid" => "未知 · 数据异常",
        "Unsupported" => "不支持",
        "Redacted" => "已脱敏",
        _ => "未知"
    } : Value switch
    {
        "Good" => "正常",
        "Poor" => "需要关注",
        "Snoozed" => "已暂停",
        "Disabled" => "已禁用",
        "Enabled" => "已启用",
        "Absent" => "未安装",
        "EnabledNotRunning" => "已启用，未运行",
        "Running" => "正在运行",
        "Off" => "关闭",
        "Audit" => "审核",
        "Enforced" => "强制执行",
        "true" => "是",
        "false" => "否",
        _ when Field == "memory.installed_kib" && ulong.TryParse(Value, out var size) => $"{size / 1048576.0:0.##} GiB",
        _ => Value ?? "未知"
    };
}

internal sealed record Report(int SchemaVersion, long CapturedAtUnix, Reading[] Observations)
{
    public DateTimeOffset Captured => DateTimeOffset.FromUnixTimeSeconds(CapturedAtUnix).ToLocalTime();

    public static Report Parse(string text)
    {
        var report = JsonSerializer.Deserialize<Report>(text, Contract.Options);
        if (report is not { SchemaVersion: 1, CapturedAtUnix: > 0 and <= 253402300799, Observations.Length: > 0 and <= 1024 }
            || report.Observations.Any(row => row is null || string.IsNullOrWhiteSpace(row.Field)
                || string.IsNullOrWhiteSpace(row.Source) || row.Freshness is not ("Fresh" or "Cached" or "Stale")
                || row.Status is not ("Present" or "Unknown" or "Redacted" or "Missing" or "AccessDenied" or "Invalid" or "Failed" or "Unsupported")
                || (row.Status == "Present" ? row.Value is null || row.Freshness != "Fresh" : row.Value is not null)))
            throw new InvalidDataException();
        return report;
    }
}

internal sealed record Draft(string Id, string Scope, ulong Revision, int Aliases);
internal sealed record Listing(int SchemaVersion, Draft[] Drafts)
{
    public static Draft[] Parse(string text)
    {
        var list = JsonSerializer.Deserialize<Listing>(text, Contract.Options);
        if (list is not { SchemaVersion: 1, Drafts.Length: <= 256 }
            || list.Drafts.Any(item => item is null || !Contract.ValidScope(item.Scope)
                || item.Id is null || !Regex.IsMatch(item.Id, @"\A[0-9a-f]{32}\z")
                || item.Aliases is not (1 or 4) || item.Revision == 0)
            || list.Drafts.DistinctBy(item => item.Id).Count() != list.Drafts.Length
            || list.Drafts.DistinctBy(item => item.Scope).Count() != list.Drafts.Length)
            throw new InvalidDataException();
        return list.Drafts;
    }
}

internal static class Contract
{
    public static readonly JsonSerializerOptions Options = new()
    {
        PropertyNamingPolicy = JsonNamingPolicy.SnakeCaseLower,
        UnmappedMemberHandling = JsonUnmappedMemberHandling.Disallow,
        RespectRequiredConstructorParameters = true
    };

    public static bool ValidScope(string? value) =>
        value is not null && Regex.IsMatch(value, @"\A[a-z0-9][a-z0-9_.-]{0,63}\z");
}
