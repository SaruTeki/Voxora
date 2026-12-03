using System;
using System.Diagnostics;
using System.IO;
using System.Windows.Forms;
using System.Reflection;
[assembly: AssemblyTitle("Voxora")]
[assembly: AssemblyDescription("Sous-titres vocaux locaux multilingues")]
[assembly: AssemblyVersion("1.4.0.0")]
class Launcher {
 [STAThread] static void Main() {
  string folder=AppDomain.CurrentDomain.BaseDirectory;
  string python=Path.Combine(folder,"python","python.exe");
  string script=Path.Combine(folder,"desktop.py");
  if(!File.Exists(python)||!File.Exists(script)) { MessageBox.Show("Extrayez tout le ZIP avant d'ouvrir Voxora.exe. Conservez les dossiers python et models avec l'application.","Voxora"); return; }
  try { Process.Start(new ProcessStartInfo(python,"-X utf8 \""+script+"\""){WorkingDirectory=folder,UseShellExecute=false,CreateNoWindow=true}); }
  catch(Exception e) { MessageBox.Show(e.Message,"Voxora"); }
 }
}
