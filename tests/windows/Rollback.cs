using System;
using System.Runtime.InteropServices;
using Microsoft.Win32.SafeHandles;

internal static class Rollback
{
    private const uint RollbackTransaction = 0;
    private const int NoUi = 2;

    [DllImport("msi.dll", CharSet = CharSet.Unicode)]
    private static extern uint MsiBeginTransaction(string name, uint flags, out uint transaction, out SafeWaitHandle ownerChanged);

    [DllImport("msi.dll", CharSet = CharSet.Unicode)]
    private static extern uint MsiInstallProduct(string path, string properties);

    [DllImport("msi.dll")]
    private static extern uint MsiEndTransaction(uint state);

    [DllImport("msi.dll")]
    private static extern uint MsiCloseHandle(uint handle);

    [DllImport("msi.dll")]
    private static extern int MsiSetInternalUI(int level, IntPtr window);

    [DllImport("msi.dll", CharSet = CharSet.Unicode)]
    private static extern int MsiQueryProductState(string product);

    public static void CheckAbsent()
    {
        if (MsiQueryProductState("{69C28F21-B483-48A3-AFEA-80E89890F506}") != -1)
            throw new InvalidOperationException("Unexpected VEIL registration");
    }

    public static void Rehearse(string package, Action checkInstalled)
    {
        CheckAbsent();
        var previous = MsiSetInternalUI(NoUi, IntPtr.Zero);
        try
        {
            Check(MsiBeginTransaction("VEIL CI rollback", 0, out var handle, out var changed));
            try
            {
                Check(MsiInstallProduct(package, "REBOOT=ReallySuppress"));
                checkInstalled();
            }
            finally
            {
                var status = MsiEndTransaction(RollbackTransaction);
                MsiCloseHandle(handle);
                changed.Dispose();
                Check(status);
            }
        }
        finally
        {
            MsiSetInternalUI(previous, IntPtr.Zero);
        }
        CheckAbsent();
    }

    private static void Check(uint code)
    {
        if (code != 0) throw new InvalidOperationException($"Windows Installer error {code}");
    }
}
