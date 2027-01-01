// Windows Service wrapper minimal untuk countimo-server.
// Dibangun saat instalasi oleh setup-wizard.ps1 memakai csc.exe .NET Framework 4.
using System;
using System.Diagnostics;
using System.IO;
using System.ServiceProcess;

public class CountimoService : ServiceBase
{
    private Process child;
    private readonly string baseDir;
    private readonly string dataDir;
    private readonly string configPath;

    public CountimoService(string explicitConfigPath)
    {
        ServiceName = "CountimoServer";
        CanStop = true;
        CanShutdown = true;
        AutoLog = true;
        baseDir = AppDomain.CurrentDomain.BaseDirectory;
        string commonAppData = Environment.GetFolderPath(Environment.SpecialFolder.CommonApplicationData);
        if (!string.IsNullOrWhiteSpace(explicitConfigPath))
        {
            configPath = explicitConfigPath;
            dataDir = Path.GetDirectoryName(configPath) ?? Path.Combine(commonAppData, "Nomia");
        }
        else
        {
            string nomiaEnv = Path.Combine(Path.Combine(commonAppData, "Nomia"), "nomia.env");
            string countimoEnv = Path.Combine(Path.Combine(commonAppData, "Countimo"), "countimo.env");
            configPath = File.Exists(nomiaEnv) ? nomiaEnv : countimoEnv;
            dataDir = Path.GetDirectoryName(configPath) ?? Path.Combine(commonAppData, "Countimo");
        }
    }

    protected override void OnStart(string[] args)
    {
        string serverExe = Path.Combine(baseDir, "countimo-server.exe");
        ProcessStartInfo psi = new ProcessStartInfo();
        psi.FileName = serverExe;
        psi.Arguments = "serve";
        psi.WorkingDirectory = baseDir;
        psi.UseShellExecute = false;
        psi.CreateNoWindow = true;
        psi.RedirectStandardOutput = true;
        psi.RedirectStandardError = true;
        psi.EnvironmentVariables["COUNTIMO_CONFIG"] = configPath;
        if (string.IsNullOrEmpty(Environment.GetEnvironmentVariable("COUNTIMO_PG_DUMP_BIN")))
        {
            string pgDump = FindPgBin("pg_dump.exe");
            if (!string.IsNullOrEmpty(pgDump))
            {
                psi.EnvironmentVariables["COUNTIMO_PG_DUMP_BIN"] = pgDump;
            }
        }
        if (string.IsNullOrEmpty(Environment.GetEnvironmentVariable("COUNTIMO_PG_RESTORE_BIN")))
        {
            string pgRestore = FindPgBin("pg_restore.exe");
            if (!string.IsNullOrEmpty(pgRestore))
            {
                psi.EnvironmentVariables["COUNTIMO_PG_RESTORE_BIN"] = pgRestore;
            }
        }

        child = new Process();
        child.StartInfo = psi;
        child.OutputDataReceived += delegate(object sender, DataReceivedEventArgs e)
        {
            if (e.Data != null)
            {
                WriteLog(e.Data);
            }
        };
        child.ErrorDataReceived += delegate(object sender, DataReceivedEventArgs e)
        {
            if (e.Data != null)
            {
                WriteLog("ERR: " + e.Data);
            }
        };
        child.Start();
        child.BeginOutputReadLine();
        child.BeginErrorReadLine();
    }

    protected override void OnStop()
    {
        StopChild();
    }

    protected override void OnShutdown()
    {
        StopChild();
    }

    private void StopChild()
    {
        if (child != null && !child.HasExited)
        {
            try
            {
                child.Kill();
                child.WaitForExit(10000);
            }
            catch
            {
                // Best-effort saat service dihentikan.
            }
        }
        child = null;
    }

    private void WriteLog(string line)
    {
        try
        {
            string logDir = Path.Combine(dataDir, "logs");
            Directory.CreateDirectory(logDir);
            File.AppendAllText(
                Path.Combine(logDir, "service.log"),
                DateTime.Now.ToString("s") + " " + line + Environment.NewLine);
        }
        catch
        {
            // Logging tidak boleh menjatuhkan service.
        }
    }

    private static string FindPgBin(string fileName)
    {
        string[] roots = new string[]
        {
            Environment.GetEnvironmentVariable("ProgramFiles"),
            Environment.GetEnvironmentVariable("ProgramFiles(x86)")
        };
        foreach (string root in roots)
        {
            if (string.IsNullOrEmpty(root))
            {
                continue;
            }
            string pgRoot = Path.Combine(root, "PostgreSQL");
            if (!Directory.Exists(pgRoot))
            {
                continue;
            }
            string[] dirs = Directory.GetDirectories(pgRoot);
            Array.Sort(dirs);
            Array.Reverse(dirs);
            foreach (string dir in dirs)
            {
                string candidate = Path.Combine(Path.Combine(dir, "bin"), fileName);
                if (File.Exists(candidate))
                {
                    return candidate;
                }
            }
        }
        return null;
    }

    public static void Main(string[] args)
    {
        string configArg = null;
        for (int i = 0; i < args.Length - 1; i++)
        {
            if (string.Equals(args[i], "--config", StringComparison.OrdinalIgnoreCase))
            {
                configArg = args[i + 1];
                break;
            }
        }
        ServiceBase.Run(new CountimoService(configArg));
    }
}
