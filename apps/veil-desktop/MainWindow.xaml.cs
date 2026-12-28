using Microsoft.Win32;
using System;
using System.ComponentModel;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text.Json;
using System.Threading;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Data;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Animation;

namespace Veil;

public partial class MainWindow : Window
{
    private readonly CancellationTokenSource lifetime = new();
    private CancellationTokenSource? collecting;
    private Report? report;
    private string? redacted;
    private Draft? pending;
    private bool busy;

    public MainWindow()
    {
        InitializeComponent();
        PreviewKeyDown += (_, e) =>
        {
            if (e.IsRepeat) return;
            if (e.Key == Key.F5 && Refresh.IsEnabled) RefreshClick(this, e);
            else if (e.Key == Key.Escape && Edit.IsVisible && !busy) CancelEdit(this, e);
            else if (Keyboard.Modifiers == ModifierKeys.Control)
            {
                if (e.Key == Key.F && Filter.IsVisible)
                {
                    Filter.Focus();
                    Filter.SelectAll();
                }
                else
                {
                    var tab = e.Key switch { Key.D1 => Identity, Key.D2 => Deployment, Key.D3 => SystemPage, _ => null };
                    if (tab == null) return;
                    tab.IsChecked = true;
                    tab.Focus();
                }
            }
            else return;
            e.Handled = true;
        };
    }

    [DllImport("msi.dll", CharSet = CharSet.Unicode)]
    private static extern int MsiQueryProductState(string product);

    private async void Start(object sender, RoutedEventArgs e)
    {
        Loaded -= Start;
        Reveal();
        await Reload();
    }

    private void Stop(object? sender, EventArgs e) => lifetime.Cancel();

    private static DoubleAnimation Fade(double from, double to, int duration, int delay = 0) =>
        new(from, to, TimeSpan.FromMilliseconds(duration))
        {
            BeginTime = TimeSpan.FromMilliseconds(delay),
            EasingFunction = new QuadraticEase { EasingMode = EasingMode.EaseOut },
            FillBehavior = FillBehavior.Stop
        };

    private void Reveal()
    {
        if (!SystemParameters.ClientAreaAnimation) return;
        var left = new RectangleGeometry();
        var right = new RectangleGeometry();
        LeftRibbon.Clip = left;
        RightRibbon.Clip = right;
        void Grow(RectangleGeometry clip, Rect start, int delay, int duration)
        {
            var animation = new RectAnimation(start, new Rect(0, 18, 100, 64), TimeSpan.FromMilliseconds(duration))
            {
                BeginTime = TimeSpan.FromMilliseconds(delay),
                EasingFunction = new QuadraticEase { EasingMode = EasingMode.EaseOut }
            };
            clip.BeginAnimation(RectangleGeometry.RectProperty, animation);
        }
        Grow(left, new Rect(0, 18, 100, 0), 0, 400);
        Grow(right, new Rect(0, 82, 100, 0), 300, 500);
        Wordmark.Opacity = 0;
        var light = Fade(0, 1, 400, 700);
        light.Completed += (_, _) => Wordmark.Opacity = 1;
        Wordmark.BeginAnimation(OpacityProperty, light);
        Mark.Opacity = .8;
        var illuminate = Fade(.8, 1, 400, 700);
        illuminate.Completed += (_, _) => Mark.Opacity = 1;
        Mark.BeginAnimation(OpacityProperty, illuminate);
        Shine.BeginAnimation(Canvas.LeftProperty, Fade(-28, 104, 400, 1000));
    }

    private void Navigate(object sender, RoutedEventArgs e)
    {
        if (!IsLoaded) return;
        if (!busy && Edit.Visibility == Visibility.Visible) CancelEdit(sender, e);
        TitleText.Text = ((RadioButton)sender).Content.ToString();
        ProfilePanel.Visibility = sender == Identity ? Visibility.Visible : Visibility.Collapsed;
        PackagePanel.Visibility = sender == Deployment ? Visibility.Visible : Visibility.Collapsed;
        InventoryPanel.Visibility = sender == Deployment ? Visibility.Collapsed : Visibility.Visible;
        ListTitle.Text = sender == Identity ? "硬件状态" : "系统状态（只读）";
        Filter.Clear();
        Problems.IsChecked = false;
        ShowRows();
        Scroll.ScrollToTop();
        if (SystemParameters.ClientAreaAnimation) Body.BeginAnimation(OpacityProperty, Fade(.55, 1, 180));
    }

    private void FilterChanged(object sender, RoutedEventArgs e) => ShowRows();

    private void ShowRows()
    {
        if (report == null) return;
        var search = Filter.Text.Trim();
        var result = report.Observations.Where(row =>
            row.Environment == (SystemPage.IsChecked == true)
            && (Problems.IsChecked != true || row.NeedsAttention)
            && $"{row.Field} {row.Label} {row.Source}".Contains(search, StringComparison.OrdinalIgnoreCase)).ToList();
        var groups = new ListCollectionView(result);
        groups.GroupDescriptions.Add(new PropertyGroupDescription(nameof(Reading.Group)));
        Rows.ItemsSource = groups;
        Empty.Visibility = result.Count > 0 ? Visibility.Collapsed : Visibility.Visible;
        Empty.Text = "没有匹配的记录";
    }

    private void SelectionChanged(object sender, SelectionChangedEventArgs e) => DescribeDraft();

    private void DescribeDraft()
    {
        if (!IsLoaded) return;
        var item = Profiles.SelectedItem as Draft;
        Rotate.IsEnabled = item != null && !busy && !Edit.IsVisible;
        Details.Text = item == null ? "尚未选择草稿" : $"草稿  ·  版本 {item.Revision}  ·  {item.Aliases} 个应用别名  ·  未激活";
        Revision.Text = item == null ? "未选择身份草稿" : $"当前草稿版本  {item.Revision}";
    }

    private void Controls()
    {
        bool idle = !busy && Edit.Visibility != Visibility.Visible;
        Refresh.IsEnabled = idle || collecting != null;
        Refresh.Content = collecting == null ? "重新采集" : "取消采集";
        Profiles.IsEnabled = NewProfile.IsEnabled = idle;
        Rotate.IsEnabled = idle && Profiles.SelectedItem != null;
        Edit.IsEnabled = !busy;
    }

    private void BeginEdit(Draft? draft)
    {
        pending = draft;
        Edit.Visibility = Visibility.Visible;
        Scope.Visibility = draft == null ? Visibility.Visible : Visibility.Collapsed;
        Scope.Clear();
        Prompt.Text = draft == null
            ? "输入非敏感作用域标签。使用小写字母、数字、点、横线或下划线，以字母或数字开头。已有标签会复用原草稿。"
            : $"为 {draft.Scope} 刷新版本 {draft.Revision} 的整套应用别名？系统、存储、网络和显示别名将一起更换，旧值不会保留。";
        Confirm.Content = draft == null ? "创建或打开" : "确认更换";
        Controls();
        if (draft == null) Scope.Focus();
    }

    private void NewClick(object sender, RoutedEventArgs e) => BeginEdit(null);
    private void RotateClick(object sender, RoutedEventArgs e)
    {
        if (Profiles.SelectedItem is Draft draft) BeginEdit(draft);
    }

    private void CancelEdit(object sender, RoutedEventArgs e)
    {
        Edit.Visibility = Visibility.Collapsed;
        pending = null;
        Scope.Clear();
        Controls();
    }

    private static bool Expected(Exception e) => e is IOException or UnauthorizedAccessException
        or JsonException or Win32Exception or OperationCanceledException or InvalidOperationException or InvalidDataException;

    private async void Apply(object sender, RoutedEventArgs e)
    {
        if (busy) return;
        var draft = pending;
        var label = draft?.Scope ?? Scope.Text;
        if (!Contract.ValidScope(label))
        {
            ProfileNotice.Text = "标签格式不正确，请检查后重试";
            return;
        }
        busy = true;
        Controls();
        ProfileNotice.Text = "正在保存…";
        try
        {
            string[] args = draft == null ? ["profile", "create", "--scope", label]
                : ["profile", "rotate", draft.Id, "--revision", draft.Revision.ToString(CultureInfo.InvariantCulture)];
            await Collector.Run(lifetime.Token, args);
            await LoadDrafts(label, lifetime.Token);
            if (Profiles.SelectedItem is not Draft saved || saved.Scope != label ||
                (draft != null && (saved.Id != draft.Id || saved.Revision != draft.Revision + 1 || saved.Aliases != 4)))
                throw new InvalidDataException();
            ProfileNotice.Text = draft == null ? "已打开本地草稿" : $"已更换整套应用别名  ·  版本 {saved.Revision}";
        }
        catch (Exception ex) when (Expected(ex))
        {
            Profiles.ItemsSource = null;
            ProfileNotice.Text = ex is RevisionException ? "版本已变化，请重新采集后再操作" : "无法确认保存结果，请重新采集并核对版本";
        }
        finally
        {
            busy = false;
            CancelEdit(sender, e);
        }
    }

    private async Task LoadDrafts(string? preferred, CancellationToken token)
    {
        var items = Listing.Parse(await Collector.Run(token, "profile", "list", "--json"));
        Profiles.ItemsSource = items;
        Profiles.SelectedItem = items.FirstOrDefault(d => d.Scope == preferred) ?? items.FirstOrDefault();
        DescribeDraft();
    }

    private async void RefreshClick(object sender, RoutedEventArgs e)
    {
        if (collecting != null) collecting.Cancel();
        else await Reload();
    }

    private async Task Reload()
    {
        if (busy) return;
        busy = true;
        using var cancel = CancellationTokenSource.CreateLinkedTokenSource(lifetime.Token);
        collecting = cancel;
        Controls();
        Copy.IsEnabled = Export.IsEnabled = false;
        Status.Text = "正在采集本机信息…";
        report = null;
        redacted = null;
        Rows.ItemsSource = null;
        Empty.Visibility = Visibility.Visible;
        Empty.Text = "正在读取本机信息";
        CollectorStatus.Text = "正在核对采集器…";
        try
        {
            PackageStatus.Text = await Task.Run(() => MsiQueryProductState("{69C28F21-B483-48A3-AFEA-80E89890F506}") switch
            {
                5 => "Windows Installer 已注册  ·  0.1.0",
                -1 => "当前用户未检测到 MSI 注册",
                _ => "安装状态未知，请检查程序和功能"
            });
            string json = await Collector.Run(cancel.Token, "report", "export", "--redacted", "--json");
            report = Report.Parse(json);
            redacted = json;
            ShowRows();
            Copy.IsEnabled = Export.IsEnabled = true;
            var missing = report.Observations.Count(r => r.Status != "Present");
            Status.Text = $"采集于 {report.Captured:yyyy-MM-dd HH:mm:ss}  ·  {report.Observations.Length} 条记录  ·  {missing} 条未取得值";
            CollectorStatus.Text = "采集器与本版本匹配  ·  发布签名尚未验证";
        }
        catch (Exception ex) when (Expected(ex))
        {
            Status.Text = cancel.IsCancellationRequested ? "已取消采集" : "采集未完成，请核对安装文件并重试";
            Empty.Text = "暂无可用数据";
            CollectorStatus.Text = "无法确认采集器状态";
        }
        try
        {
            if (cancel.IsCancellationRequested) return;
            await LoadDrafts((Profiles.SelectedItem as Draft)?.Scope, cancel.Token);
            ProfileNotice.Text = "草稿只保存应用别名，不更改硬件或 Windows 标识";
        }
        catch (Exception ex) when (Expected(ex))
        {
            Profiles.ItemsSource = null;
            DescribeDraft();
            ProfileNotice.Text = "无法读取本地草稿，请检查当前用户的凭据管理器";
        }
        finally
        {
            collecting = null;
            busy = false;
            Controls();
        }
    }

    private void Maintenance(object sender, RoutedEventArgs e)
    {
        try
        {
            Process.Start(new ProcessStartInfo(System.IO.Path.Combine(Environment.SystemDirectory, "control.exe"), "appwiz.cpl")
                { UseShellExecute = false, WorkingDirectory = Environment.SystemDirectory });
        }
        catch (Exception ex) when (Expected(ex)) { Status.Text = "无法打开程序和功能，请从 Windows 设置中管理应用"; }
    }

    private void CopySummary(object sender, RoutedEventArgs e)
    {
        if (report == null) return;
        var rows = report.Observations.Select(r => $"{r.Label}  {r.Display}  [{r.Source} · {r.Freshness}]");
        try
        {
            Clipboard.SetText(string.Join(Environment.NewLine, rows));
            Status.Text = "已复制全部脱敏采集结果，不含草稿信息";
        }
        catch (ExternalException) { Status.Text = "剪贴板正在使用中，请稍后重试"; }
    }

    private async void ExportReport(object sender, RoutedEventArgs e)
    {
        if (redacted is not string data || report == null) return;
        var dialog = new SaveFileDialog { FileName = $"VEIL-{report.Captured:yyyyMMdd-HHmmss}.json", Filter = "JSON|*.json" };
        if (dialog.ShowDialog(this) != true) return;
        try
        {
            await File.WriteAllTextAsync(dialog.FileName, data);
            Status.Text = "已导出脱敏报告，包含系统能力和网络统计";
        }
        catch (Exception ex) when (Expected(ex)) { Status.Text = "无法保存报告，请检查目标文件夹"; }
    }
}
