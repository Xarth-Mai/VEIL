using System;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Security.Cryptography;
using System.Threading;
using System.Windows.Automation;
using Veil;

static void Require(bool condition, string message)
{
    if (!condition) throw new InvalidOperationException(message);
}

static string Hash(string path) => Convert.ToHexString(SHA256.HashData(File.ReadAllBytes(path)));

static void Installer(string action, string package)
{
    var start = new ProcessStartInfo(Path.Combine(Environment.SystemDirectory, "msiexec.exe"))
    {
        UseShellExecute = false, ArgumentList = { action, package, "/qn", "/norestart" }
    };
    using var process = Process.Start(start)!;
    Require(process.WaitForExit(120000) && process.ExitCode == 0, $"MSI {action} failed");
}

static string Run(string path, params string[] args)
{
    var start = new ProcessStartInfo(path) { UseShellExecute = false, RedirectStandardOutput = true };
    foreach (var arg in args) start.ArgumentList.Add(arg);
    using var process = Process.Start(start)!;
    var output = process.StandardOutput.ReadToEndAsync();
    Require(process.WaitForExit(30000) && process.ExitCode == 0, "Draft command failed");
    return output.GetAwaiter().GetResult();
}

static void WindowCheck(string path)
{
    using var process = Process.Start(new ProcessStartInfo(path) { UseShellExecute = false })!;
    try
    {
        bool Wait(Func<bool> check) => SpinWait.SpinUntil(() =>
        {
            process.Refresh();
            Require(!process.HasExited, "Desktop closed unexpectedly");
            Thread.Sleep(100);
            return check();
        }, 30000);

        Require(Wait(() => process.MainWindowHandle != IntPtr.Zero), "No desktop window");
        var root = AutomationElement.FromHandle(process.MainWindowHandle);
        AutomationElement? Find(string id) => root.FindFirst(TreeScope.Descendants,
            new PropertyCondition(AutomationElement.AutomationIdProperty, id));
        void Ready(string id) => Require(Wait(() => Find(id) is { Current.IsEnabled: true, Current.IsOffscreen: false }),
            $"Control unavailable: {id}");
        void Click(string id)
        {
            Ready(id);
            ((InvokePattern)Find(id)!.GetCurrentPattern(InvokePattern.Pattern)).Invoke();
        }
        void Select(string id)
        {
            Ready(id);
            ((SelectionItemPattern)Find(id)!.GetCurrentPattern(SelectionItemPattern.Pattern)).Select();
        }
        Ready("Export");
        Ready("Rotate");
        Select("SystemPage");
        Ready("Filter");
        Select("Deployment");
        Ready("PackageStatus");
        Select("Identity");
        Click("Rotate");
        Click("Confirm");
        Ready("Rotate");
        Click("Refresh");
        Ready("Export");
        Ready("Rotate");
    }
    finally
    {
        if (!process.HasExited)
        {
            process.CloseMainWindow();
            if (!process.WaitForExit(5000)) process.Kill();
        }
    }
}

Require(Environment.GetEnvironmentVariable("GITHUB_ACTIONS") == "true"
    && Environment.GetEnvironmentVariable("RUNNER_ENVIRONMENT") == "github-hosted"
    && Environment.Is64BitProcess, "Disposable GitHub-hosted x64 runner required");
var bundle = Path.GetFullPath(args.Single());
var package = Path.Combine(bundle, "Veil.msi");
var root = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), "VEIL");
var cli = Path.Combine(root, "veil.exe");
var desktop = Path.Combine(root, "Veil.Desktop.exe");
var expected = Hash(Path.Combine(bundle, "veil.exe"));
var expectedDesktop = Hash(Path.Combine(bundle, "Veil.Desktop.exe"));
Require(!Directory.Exists(root), "Existing install directory");
var referenceCli = Path.Combine(bundle, "veil.exe");
Draft ReadDraft() => Listing.Parse(Run(referenceCli,"profile","list","--json")).Single();
Require(Listing.Parse(Run(referenceCli,"profile","list","--json")).Length == 0, "Expected an empty draft store");
Run(referenceCli, "profile", "create", "--scope", "ci.desktop");
var before = ReadDraft();
Rollback.Rehearse(package, () => Require(Hash(cli) == expected && Hash(desktop) == expectedDesktop,
    "Transaction did not stage both files"));
Require(!File.Exists(cli) && !File.Exists(desktop), "Rollback left installed files");
Require(ReadDraft() == before, "Rollback changed the draft");
Installer("/i", package);
try
{
    Require(Hash(cli) == expected && Hash(desktop) == expectedDesktop, "Installed files differ");
    WindowCheck(desktop);
    var after = ReadDraft();
    Require(after.Id == before.Id && after.Revision == before.Revision + 1 && after.Aliases == 4,
            "Rotation did not persist exactly once");
    var moved = Path.Combine(root, "veil.exe.test-backup");
    File.Move(cli, moved);
    try
    {
        Installer("/fp", package);
        Require(Hash(cli) == expected, "Missing collector not restored");
    }
    finally
    {
        if (!File.Exists(cli)) File.Move(moved, cli);
        else if (Hash(moved) == expected) File.Delete(moved);
    }
    var timestamp = File.GetLastWriteTimeUtc(cli);
    Installer("/fp", package);
    Require(Hash(cli) == expected && File.GetLastWriteTimeUtc(cli) == timestamp, "Second repair rewrote the collector");
    Require(ReadDraft() == after, "Repair changed the draft");
}
finally
{
    Installer("/x", package);
}
Rollback.CheckAbsent();
Require(!File.Exists(cli) && !File.Exists(desktop), "Owned files remain after removal");
Require(ReadDraft() == (before with { Revision = before.Revision + 1 }), "Uninstall changed the draft");
Console.WriteLine("VEIL installation, UI, repair and uninstall smoke passed");
