using System;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Security.Cryptography;
using System.Threading;
using System.Threading.Tasks;

namespace Veil;

internal static class Collector
{
    private static readonly string Binary = Path.Combine(AppContext.BaseDirectory, "veil.exe");
    private static readonly string? Expected = typeof(Collector).Assembly
        .GetCustomAttributes<AssemblyMetadataAttribute>().SingleOrDefault(a => a.Key == "CollectorSha256")?.Value;

    public static async Task<string> Run(CancellationToken lifetime, params string[] args)
    {
        using var deadline = CancellationTokenSource.CreateLinkedTokenSource(lifetime);
        deadline.CancelAfter(TimeSpan.FromSeconds(20));
        var token = deadline.Token;
        token.ThrowIfCancellationRequested();
        using var file = File.Open(Binary, FileMode.Open, FileAccess.Read, FileShare.Read);
        var hash = await SHA256.HashDataAsync(file, token).ConfigureAwait(false);
        if (!string.Equals(Convert.ToHexString(hash), Expected, StringComparison.OrdinalIgnoreCase))
            throw new InvalidDataException("Collector mismatch");

        var start = new ProcessStartInfo(Binary)
        {
            WorkingDirectory = AppContext.BaseDirectory,
            UseShellExecute = false,
            CreateNoWindow = true,
            RedirectStandardOutput = true,
            RedirectStandardError = true
        };
        foreach (var arg in args) start.ArgumentList.Add(arg);
        token.ThrowIfCancellationRequested();
        using var child = Process.Start(start) ?? throw new IOException();
        try
        {
            var errors = Read(child.StandardError, 4096, token);
            string output = await Read(child.StandardOutput, 256 * 1024, token);
            string error = await errors;
            await child.WaitForExitAsync(token);
            if (child.ExitCode == 0 || (child.ExitCode == 4 && args[0] == "report")) return output;
            if (error.Trim() == "Profile: Conflict") throw new RevisionException();
            throw new IOException();
        }
        finally
        {
            try { if (!child.HasExited) child.Kill(); }
            catch (InvalidOperationException) when (child.HasExited) { }
        }
    }

    private static async Task<string> Read(StreamReader reader, int limit, CancellationToken token)
    {
        char[] chars = new char[limit + 1];
        int n = await reader.ReadBlockAsync(chars.AsMemory(), token);
        if (n > limit) throw new InvalidDataException();
        return new string(chars, 0, n);
    }
}

internal sealed class RevisionException : IOException;
