using System;
using System.Diagnostics;
using System.IO;
using System.Windows.Forms;
using System.Reflection;
[assembly: AssemblyTitle("Voxora")]
[assembly: AssemblyDescription("Sous-titres vocaux locaux multilingues")]
[assembly: AssemblyProduct("Voxora")]
[assembly: AssemblyCompany("SaruTeki")]
[assembly: AssemblyCopyright("Copyright © 2026 SaruTeki")]
[assembly: AssemblyVersion("1.5.4.0")]
[assembly: AssemblyFileVersion("1.5.4.0")]
class Launcher {
 [STAThread] static void Main() {
  string folder=AppDomain.CurrentDomain.BaseDirectory;
  string python=Path.Combine(folder,"python","python.exe");
  string script=Path.Combine(folder,"desktop.py");
  if(!File.Exists(python)||!File.Exists(script)) { MessageBox.Show("Extract the complete ZIP before opening Voxora.exe. Keep the python and models folders with the application.","Voxora"); return; }
  try {
   var start=new ProcessStartInfo(python,"-X utf8 \""+script+"\""){WorkingDirectory=folder,UseShellExecute=false,CreateNoWindow=true};
   string location=Path.Combine(folder,"data-location.txt");
   if(File.Exists(location)) start.EnvironmentVariables["VOXORA_DATA_DIR"]=File.ReadAllText(location).Trim();
   Process.Start(start);
  }
  catch(Exception e) { MessageBox.Show(e.Message,"Voxora"); }
 }
}
