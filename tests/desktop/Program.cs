using System;
using System.IO;
using System.Linq;
using System.Text.Json;
using System.Xml.Linq;
using Veil;

static void Check(bool condition)
{
    if (!condition) throw new Exception("Contract check failed");
}

static void Reject(Action parse)
{
    try { parse(); }
    catch (Exception e) when (e is InvalidDataException or JsonException) { return; }
    throw new Exception("Invalid response accepted");
}

static double Luminance(string hex)
{
    var rgb = Convert.FromHexString(hex.TrimStart('#'));
    double Linear(byte channel)
    {
        double value = channel / 255.0;
        return value <= .04045 ? value / 12.92 : Math.Pow((value + .055) / 1.055, 2.4);
    }
    return .2126 * Linear(rgb[0]) + .7152 * Linear(rgb[1]) + .0722 * Linear(rgb[2]);
}

var palette = XDocument.Load(Path.Combine(AppContext.BaseDirectory, "Palette.xaml"))
    .Descendants().Where(node => node.Name.LocalName == "SolidColorBrush")
    .ToDictionary(node => node.Attributes().Single(a => a.Name.LocalName == "Key").Value,
        node => node.Attribute("Color")!.Value);
foreach (string text in new[] { "Ink", "Muted" })
foreach (string background in new[] { "CanvasBrush", "Surface" })
{
    double ratio = (Luminance(palette[text]) + .05) / (Luminance(palette[background]) + .05);
    Check(ratio >= 4.5);
    Console.WriteLine($"{text} on {background}: {ratio:F2}");
}

var sample = File.ReadAllText(Path.Combine(AppContext.BaseDirectory, "report.json"));
var result = Report.Parse(sample);
Check(result.Observations[0].Display == "16 GiB");
Check(result.Observations[1].Environment && result.Observations[1].Display.Contains("权限不足"));
Check(result.Observations[2].Display == "已脱敏");
Reject(() => Report.Parse(sample.Replace("Fresh", "Cached")));
Reject(() => Report.Parse(sample.Replace("null", "\"unexpected\"")));
Reject(() => Report.Parse(sample.Replace("schema_version\":1", "schema_version\":2")));
Reject(() => Report.Parse(sample.Replace("\"source\"", "\"device_ref\":\"private\",\"source\"")));
Reject(() => Report.Parse("{}"));
var state = new Reading("security.vbs", "Win32_DeviceGuard", "Fresh", "Present", "EnabledNotRunning");
Check(state.Environment && state.Display != (state with { Value = "Running" }).Display);
Check((state with { Field = "feature.wsl" }).Group != state.Group);
Check((state with { Field = "security.firewall_health", Value = "Poor" }).NeedsAttention);
Check((state with { Field = "updates.reboot_required", Value = "true" }).NeedsAttention);
Check(!(state with { Field = "feature.wsl", Value = "Disabled" }).NeedsAttention);
const string draft = """
{"schema_version":1,"drafts":[{"scope":"lab.one","id":"00112233445566778899aabbccddeeff","revision":3,"aliases":4}]}
""";
Check(Listing.Parse(draft).Single().Revision == 3);
Reject(() => Listing.Parse(draft.Replace("lab.one","../bad")));
Reject(() => Listing.Parse(draft.Replace("aliases\":4","aliases\":2")));
Reject(() => Listing.Parse(draft.Replace("revision\":3","revision\":0")));
if (args.Length == 2)
{
    var actual = Report.Parse(File.ReadAllText(args[0]));
    Check(actual.Observations.Any(item => item.Field == "windows.build"));
    Check(actual.Observations.Any(item => item.Field == "cpu.logical_active"));
    Check(Listing.Parse(File.ReadAllText(args[1])).Any(item => item.Scope == "ci.first" && item.Revision == 2));
}
Console.WriteLine("VEIL desktop contracts passed");
