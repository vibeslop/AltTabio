using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Reflection;
using System.Security.AccessControl;
using System.Security.Principal;
using System.Text;
using System.Windows.Forms;

[assembly: AssemblyTitle("AltTabio Setup")]
[assembly: AssemblyProduct("AltTabio")]
[assembly: AssemblyCompany("VibeSlop")]

public static class Setup
{
    const string App = "AltTabio.exe";
    const string FailedVerification = "AltTabio couldn’t verify the app. Download the installer again from the AltTabio website.";
    const string ExitFirst = "Exit AltTabio from its system tray icon, then open the installer again.";
    static readonly string[] Files = { "LICENSE", "THIRD_PARTY_LICENSES.md", App };
    static readonly Assembly Package = typeof(Setup).Assembly;
    static readonly Version Release = Package.GetName().Version;

    [STAThread]
    static int Main()
    {
        try
        {
            bool first;
            using (var guard = new System.Threading.Mutex(true, @"Local\AltTabio.Setup", out first))
            {
                if (!first) return 0;
                try { Install(ReadPackage()); }
                finally { guard.ReleaseMutex(); }
            }
        }
        catch (InvalidOperationException error)
        {
            MessageBox.Show(error.Message, "AltTabio Setup", MessageBoxButtons.OK, MessageBoxIcon.Information);
            return 1;
        }
        catch (Exception error)
        {
            MessageBox.Show(error.Message, "AltTabio Setup", MessageBoxButtons.OK, MessageBoxIcon.Error);
            return 1;
        }
        if (Environment.UserInteractive)
        {
            try { Notify(); }
            catch (System.ComponentModel.Win32Exception) { /* The app is running even if the shell cannot notify. */ }
        }
        return 0;
    }

    // The release build checks the same embedded bytes as the end user's copy.
    public static void Verify() { ReadPackage(); }

    static byte[] ReadExactly(Stream stream, long length, int limit)
    {
        if (length <= 0 || length > limit) throw new InvalidDataException(FailedVerification);
        var bytes = new byte[(int)length];
        int offset = 0;
        while (offset < bytes.Length)
        {
            int count = stream.Read(bytes, offset, bytes.Length - offset);
            if (count == 0) throw new InvalidDataException(FailedVerification);
            offset += count;
        }
        if (stream.ReadByte() != -1) throw new InvalidDataException(FailedVerification);
        return bytes;
    }

    static byte[] Resource(string name, int limit)
    {
        using (var stream = Package.GetManifestResourceStream(name))
        {
            if (stream == null) throw new InvalidDataException(FailedVerification);
            return ReadExactly(stream, stream.Length, limit);
        }
    }

    static Dictionary<string, byte[]> ReadPackage()
    {
        var archive = Resource("archive", 100 * 1024 * 1024);
        var signature = Encoding.UTF8.GetString(Resource("signature", 4096));
        var key = Encoding.ASCII.GetString(Resource("release-key", 4096)).Split('\n')[1].Trim();
        var version = Release.ToString(3);
        var identity = "AltTabio windows update v1; version=" + version
            + "; platform=windows-x64; asset=AltTabio-" + version + "-windows-x64.zip";
        if (AltTabioRelease.Check(archive, signature, key, identity) != null)
            throw new InvalidDataException(FailedVerification);

        // Never use an archive entry's path as an installation path.
        var payload = new Dictionary<string, byte[]>(StringComparer.Ordinal);
        using (var zip = new ZipArchive(new MemoryStream(archive, false), ZipArchiveMode.Read))
        {
            if (zip.Entries.Count != Files.Length) throw new InvalidDataException(FailedVerification);
            foreach (string name in Files)
            {
                var entry = zip.GetEntry(name);
                if (entry == null || entry.FullName != name) throw new InvalidDataException(FailedVerification);
                using (var stream = entry.Open())
                    payload.Add(name, ReadExactly(stream, entry.Length, (name == App ? 50 : 1) * 1024 * 1024));
            }
        }
        return payload;
    }

    static bool Administrator(IdentityReference owner)
    {
        var sid = (SecurityIdentifier)owner;
        return sid.IsWellKnown(WellKnownSidType.BuiltinAdministratorsSid)
            || sid.IsWellKnown(WellKnownSidType.LocalSystemSid)
            || sid.Value == "S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464"; // TrustedInstaller
    }

    // Existing installations must be safe for an elevated app, including its settings.
    static void CheckPath(string path, bool directory)
    {
        var problem = new IOException("Setup needs a protected folder without links. Check the permissions on " + path + ".");
        var attributes = File.GetAttributes(path);
        if ((attributes & FileAttributes.ReparsePoint) != 0
            || ((attributes & FileAttributes.Directory) != 0) != directory) throw problem;
        FileSystemSecurity security = directory
            ? (FileSystemSecurity)Directory.GetAccessControl(path) : File.GetAccessControl(path);
        var descriptor = new RawSecurityDescriptor(security.GetSecurityDescriptorBinaryForm(), 0);
        if (descriptor.DiscretionaryAcl == null || !Administrator(descriptor.Owner)) throw problem;
        const FileSystemRights write = FileSystemRights.Write | FileSystemRights.Delete
            | FileSystemRights.DeleteSubdirectoriesAndFiles | FileSystemRights.ChangePermissions
            | FileSystemRights.TakeOwnership;
        foreach (FileSystemAccessRule rule in security.GetAccessRules(true, true, typeof(SecurityIdentifier)))
        {
            if (rule.AccessControlType == AccessControlType.Allow
                && (rule.PropagationFlags & PropagationFlags.InheritOnly) == 0
                && (rule.FileSystemRights & write) != 0 && !Administrator(rule.IdentityReference))
                throw problem;
        }
    }

    static bool Running(string app)
    {
        bool running = false;
        var processes = Process.GetProcessesByName("AltTabio");
        try
        {
            foreach (var process in processes)
            {
                if (process.HasExited) continue;
                if (!String.Equals(process.MainModule.FileName, app, StringComparison.OrdinalIgnoreCase))
                    throw new InvalidOperationException(ExitFirst);
                running = true;
            }
        }
        finally { foreach (var process in processes) process.Dispose(); }
        return running;
    }

    static bool Matches(string path, byte[] data)
    {
        return File.Exists(path) && new FileInfo(path).Length == data.Length
            && File.ReadAllBytes(path).SequenceEqual(data);
    }

    static void Install(Dictionary<string, byte[]> payload)
    {
        string programs = Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles);
        if (!Environment.Is64BitProcess || Environment.OSVersion.Version.Major < 10 || String.IsNullOrEmpty(programs))
            throw new IOException("AltTabio needs 64-bit Windows 10 or 11.");
        CheckPath(programs, true);
        string folder = Path.Combine(programs, "AltTabio");
        string app = Path.Combine(folder, App);
        bool fresh = !Directory.Exists(folder);
        if (!fresh)
        {
            CheckPath(folder, true);
            foreach (string name in Files.Concat(new[] { "AltTabio.ini" }))
            {
                string file = Path.Combine(folder, name);
                if (File.Exists(file) || Directory.Exists(file)) CheckPath(file, false);
            }
            if (File.Exists(app))
            {
                Version existing;
                if (Version.TryParse(FileVersionInfo.GetVersionInfo(app).ProductVersion, out existing)
                    && existing > Release)
                    throw new InvalidOperationException("A newer version of AltTabio is already installed.");
            }
        }
        bool running = Running(app);
        if (running && !Matches(app, payload[App])) throw new InvalidOperationException(ExitFirst);
        if (fresh || Files.Any(name => !Matches(Path.Combine(folder, name), payload[name])))
            Publish(payload, programs, folder, fresh);
        if (running) return;
        using (var process = Process.Start(new ProcessStartInfo(app) { WorkingDirectory = folder, UseShellExecute = false }))
        {
            if (process == null || process.WaitForExit(500))
                throw new IOException("AltTabio was installed but did not start. Open " + app + " to try again.");
        }
    }

    // Stage only in Program Files. A first install becomes visible in a single rename.
    static void Publish(Dictionary<string, byte[]> payload, string programs, string folder, bool fresh)
    {
        string stage = Path.Combine(programs, "AltTabio-Setup-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(stage);
        CheckPath(stage, true);
        try
        {
            foreach (string name in Files)
            {
                string file = Path.Combine(stage, name);
                using (var stream = File.Open(file, FileMode.CreateNew, FileAccess.Write, FileShare.None))
                    stream.Write(payload[name], 0, payload[name].Length);
                CheckPath(file, false);
            }
            var info = FileVersionInfo.GetVersionInfo(Path.Combine(stage, App));
            if (info.OriginalFilename != App || info.ProductVersion != Release.ToString(3))
                throw new InvalidDataException(FailedVerification);
            if (fresh) Directory.Move(stage, folder);
            else
            {
                // Replace the executable last. Never touch AltTabio.ini or stop a running app.
                foreach (string name in Files)
                {
                    string target = Path.Combine(folder, name);
                    string source = Path.Combine(stage, name);
                    if (Matches(target, payload[name])) continue;
                    if (File.Exists(target)) File.Replace(source, target, null);
                    else File.Move(source, target);
                }
            }
        }
        finally { if (Directory.Exists(stage)) Directory.Delete(stage, true); }
    }

    static void Notify()
    {
        using (var icon = Icon.ExtractAssociatedIcon(Package.Location))
        using (var notice = new NotifyIcon { Icon = icon, Text = "AltTabio Setup", Visible = true })
        using (var timer = new Timer { Interval = 5000 })
        {
            timer.Tick += delegate { Application.ExitThread(); };
            notice.BalloonTipClosed += delegate { Application.ExitThread(); };
            timer.Start();
            notice.ShowBalloonTip(4000, "AltTabio is ready", "Press Alt+Tab to switch windows.", ToolTipIcon.None);
            Application.Run();
        }
    }
}
