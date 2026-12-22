using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Reflection;
using System.Threading;
using System.Windows.Forms;
using Microsoft.Win32;
[assembly: AssemblyTitle("Voxora Uninstall")]
[assembly: AssemblyDescription("Désinstalleur de Voxora")]
[assembly: AssemblyProduct("Voxora")]
[assembly: AssemblyCompany("SaruTeki")]
[assembly: AssemblyCopyright("Copyright © 2026 SaruTeki")]
[assembly: AssemblyVersion("1.6.1.0")]
[assembly: AssemblyFileVersion("1.6.1.0")]
static class Uninstaller {
 const string Version="1.6.1";
 static readonly string[] languages={"fr","en","de","es"};
 internal static int lang=0;static bool languageSet=false,silent=false,modeGiven=false,purge=false;
 static string appRoot="",installRoot="";internal static string dataDir="";static string registryAppKey=@"Software\Voxora",shortcutPrograms="",shortcutDesktop="",resultPath="";
 static int waitPid=0;
 static readonly List<string> errors=new List<string>();
 static string L(string fr,string en,string de,string es){return new string[]{fr,en,de,es}[lang];}
 static int LanguageIndex(string code){for(int i=0;i<languages.Length;i++)if(languages[i]==code)return i;return 0;}
 static bool IsInside(string child,string root){
  try{
   if(String.IsNullOrEmpty(child)||String.IsNullOrEmpty(root))return false;
   string c=Path.GetFullPath(child),r=Path.GetFullPath(root);
   if(!r.EndsWith(Path.DirectorySeparatorChar.ToString()))r+=Path.DirectorySeparatorChar;
   return c.StartsWith(r,StringComparison.OrdinalIgnoreCase);
  }catch{return false;}
 }
 static void ClearReadOnly(string dir){
  try{
   foreach(string entry in Directory.GetFileSystemEntries(dir)){
    try{
     FileAttributes a=File.GetAttributes(entry);
     if((a&FileAttributes.ReadOnly)!=0)File.SetAttributes(entry,a&~FileAttributes.ReadOnly);
     if((a&FileAttributes.Directory)!=0)ClearReadOnly(entry);
    }catch{}
   }
  }catch{}
 }
 static string LongPath(string path){
  path=Path.GetFullPath(path);
  if(path.StartsWith(@"\\?\"))return path;
  if(path.StartsWith(@"\\"))return @"\\?\UNC\"+path.Substring(2);
  return @"\\?\"+path;
 }
 static void DeleteLong(string lp){
  FileAttributes a=File.GetAttributes(lp);
  if((a&FileAttributes.Directory)==0){try{File.SetAttributes(lp,FileAttributes.Normal);}catch{}File.Delete(lp);return;}
  try{File.SetAttributes(lp,FileAttributes.Normal);}catch{}
  foreach(string entry in Directory.GetFileSystemEntries(lp))DeleteLong(entry);
  Directory.Delete(lp,false);
 }
 static bool DeleteTree(string path){
  for(int attempt=0;attempt<24;attempt++){
   if(!Directory.Exists(path)&&!File.Exists(path))return true;
   try{
    if(File.Exists(path)){try{File.SetAttributes(path,FileAttributes.Normal);}catch{}File.Delete(path);}
    else{ClearReadOnly(path);Directory.Delete(path,true);}
    return true;
   }catch{Thread.Sleep(250);}
  }
  try{DeleteLong(LongPath(path));}catch{}
  return !Directory.Exists(path)&&!File.Exists(path);
 }
 static bool IsCompleteInstall(string folder){return File.Exists(Path.Combine(folder,"Voxora.exe"))&&File.Exists(Path.Combine(folder,"desktop.py"))&&File.Exists(Path.Combine(folder,"python","python.exe"));}
 static bool IsOnlyCache(string dir){
  try{
   foreach(string sub in Directory.GetDirectories(dir))return false;
   foreach(string file in Directory.GetFiles(dir)){
    string name=Path.GetFileName(file);
    if(!(name.StartsWith("Voxora-",StringComparison.OrdinalIgnoreCase)&&name.EndsWith(".zip",StringComparison.OrdinalIgnoreCase)))return false;
   }
   return true;
  }catch{return false;}
 }
 static bool IsSafeDataDir(string dir){
  try{
   string full=Path.GetFullPath(dir).TrimEnd(Path.DirectorySeparatorChar);
   string rootPath=Path.GetPathRoot(full).TrimEnd(Path.DirectorySeparatorChar);
   if(String.Equals(full,rootPath,StringComparison.OrdinalIgnoreCase))return false;
   string[] forbidden={Environment.GetFolderPath(Environment.SpecialFolder.UserProfile),Environment.GetFolderPath(Environment.SpecialFolder.Windows),Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData),Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles),Environment.GetFolderPath(Environment.SpecialFolder.ProgramFilesX86)};
   foreach(string f in forbidden){
    if(String.IsNullOrEmpty(f))continue;
    string ff=Path.GetFullPath(f).TrimEnd(Path.DirectorySeparatorChar);
    if(String.Equals(full,ff,StringComparison.OrdinalIgnoreCase))return false;
    if(IsInside(ff,full))return false;
   }
   if(IsInside(appRoot,full))return false;
   return true;
  }catch{return false;}
 }
 static bool ParseArgs(string[] args){
  for(int i=0;i<args.Length;i++){
   string a=args[i],v=i+1<args.Length?args[i+1]:"";
   if(a=="--app-root"&&v.Length>0){appRoot=Path.GetFullPath(v);i++;}
   else if(a=="--install-root"&&v.Length>0){installRoot=Path.GetFullPath(v);i++;}
   else if(a=="--data-dir"&&v.Length>0){dataDir=Path.GetFullPath(v);i++;}
   else if(a=="--mode"&&v.Length>0){purge=String.Equals(v,"purge",StringComparison.OrdinalIgnoreCase);modeGiven=true;i++;}
   else if(a=="--keep"){purge=false;modeGiven=true;}
   else if(a=="--purge"){purge=true;modeGiven=true;}
   else if(a=="--language"&&v.Length>0){lang=LanguageIndex(v.ToLowerInvariant());languageSet=true;i++;}
   else if(a=="--wait-pid"&&v.Length>0){int.TryParse(v,out waitPid);i++;}
   else if(a=="--silent"){silent=true;}
   else if(a=="--registry-app"&&v.Length>0){registryAppKey=v;i++;}
   else if(a=="--shortcut-programs"&&v.Length>0){shortcutPrograms=Path.GetFullPath(v);i++;}
   else if(a=="--shortcut-desktop"&&v.Length>0){shortcutDesktop=Path.GetFullPath(v);i++;}
   else if(a=="--result"&&v.Length>0){resultPath=Path.GetFullPath(v);i++;}
   else return false;
  }
  if(appRoot.Length>0){
   if(!Directory.Exists(appRoot))return false;
   if(installRoot.Length==0)installRoot=Path.GetDirectoryName(appRoot);
   if(String.IsNullOrEmpty(installRoot)||!IsInside(appRoot,installRoot))return false;
   if(dataDir.Length==0)dataDir=ResolveDataDir(appRoot,installRoot);
  }
  return true;
 }
 static string ResolveDataDir(string app,string root){
  try{
   string location=Path.Combine(app,"data-location.txt");
   if(File.Exists(location)){
    string saved=File.ReadAllText(location).Trim();
    if(saved.Length>0&&Path.IsPathRooted(saved))return Path.GetFullPath(saved);
   }
   string info=Path.Combine(app,"INSTALLATION-INFO.txt");
   if(File.Exists(info)){
    foreach(string line in File.ReadAllLines(info)){
     if(line.StartsWith("Settings and models:",StringComparison.OrdinalIgnoreCase)){
      int colon=line.IndexOf(':');
      string value=line.Substring(colon+1).Trim();
      if(value.Length>0&&Path.IsPathRooted(value))return Path.GetFullPath(value);
     }
    }
   }
  }catch{}
  string local=Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
  string standard=Path.Combine(local,"Programs","Voxora");
  if(String.Equals(root.TrimEnd(Path.DirectorySeparatorChar),standard.TrimEnd(Path.DirectorySeparatorChar),StringComparison.OrdinalIgnoreCase))return Path.Combine(local,"Voxora");
  return Path.Combine(root,"Data");
 }
 static void ResolveStandalone(){
  string dir=Path.GetFullPath(AppDomain.CurrentDomain.BaseDirectory.TrimEnd(Path.DirectorySeparatorChar));
  if(!File.Exists(Path.Combine(dir,"desktop.py"))&&!File.Exists(Path.Combine(dir,"Voxora.exe")))return;
  appRoot=dir;installRoot=Path.GetDirectoryName(appRoot);
  dataDir=ResolveDataDir(appRoot,installRoot);
  if(!languageSet){
   try{
    string settings=Path.Combine(dataDir,"settings.json");
    if(File.Exists(settings)){
     string json=File.ReadAllText(settings);
     if(json.Contains("\"interface_language\": \"English\"")||json.Contains("\"interface_language\":\"English\""))lang=1;
     else if(json.Contains("Deutsch"))lang=2;
     else if(json.Contains("Español"))lang=3;
     else lang=0;
     languageSet=true;
    }
   }catch{}
  }
  if(!languageSet){
   string code=System.Globalization.CultureInfo.CurrentUICulture.TwoLetterISOLanguageName;
   lang=code=="fr"?0:code=="de"?2:code=="es"?3:1;
   languageSet=true;
  }
 }
 static void AddArg(List<string> parts,string name,string value){
  if(String.IsNullOrEmpty(value))return;
  parts.Add(name);parts.Add(value);
 }
 static string JoinArgs(List<string> parts){
  List<string> quoted=new List<string>();
  foreach(string part in parts){
   string p=part.Replace("\"","\\\"");
   quoted.Add("\""+p+"\"");
  }
  return String.Join(" ",quoted.ToArray());
 }
 static int Relaunch(){
  try{
   string temp=Path.Combine(Path.GetTempPath(),"Voxora-uninstall-"+Guid.NewGuid().ToString("N")+".exe");
   File.Copy(Application.ExecutablePath,temp,true);
   List<string> parts=new List<string>();
   AddArg(parts,"--app-root",appRoot);
   AddArg(parts,"--install-root",installRoot);
   AddArg(parts,"--data-dir",dataDir);
   AddArg(parts,"--mode",purge?"purge":"keep");
   AddArg(parts,"--language",languages[lang]);
   if(waitPid>0)AddArg(parts,"--wait-pid",waitPid.ToString());
   AddArg(parts,"--registry-app",registryAppKey);
   AddArg(parts,"--shortcut-programs",shortcutPrograms);
   AddArg(parts,"--shortcut-desktop",shortcutDesktop);
   AddArg(parts,"--result",resultPath);
   if(silent)parts.Add("--silent");
   ProcessStartInfo info=new ProcessStartInfo(temp,JoinArgs(parts));
   info.UseShellExecute=false;info.WorkingDirectory=Path.GetTempPath();
   Process.Start(info);
   return 0;
  }catch(Exception error){
   errors.Add(error.Message);
   return 1;
  }
 }
 static string ShortcutTarget(string path){
  try{
   Type shellType=Type.GetTypeFromProgID("WScript.Shell");
   if(shellType==null)return "";
   dynamic shell=Activator.CreateInstance(shellType);
   dynamic link=shell.CreateShortcut(path);
   return Convert.ToString(link.TargetPath)??"";
  }catch{return "";}
 }
 static void RemoveShortcuts(){
  string programs=shortcutPrograms.Length>0?shortcutPrograms:Environment.GetFolderPath(Environment.SpecialFolder.Programs);
  string desktop=shortcutDesktop.Length>0?shortcutDesktop:Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory);
  string[] names={"Voxora.lnk","Désinstaller Voxora.lnk","Uninstall Voxora.lnk","Voxora deinstallieren.lnk","Desinstalar Voxora.lnk"};
  foreach(string dir in new[]{programs,desktop}){
   if(String.IsNullOrEmpty(dir)||!Directory.Exists(dir))continue;
   foreach(string name in names){
    try{
     string file=Path.Combine(dir,name);
     if(!File.Exists(file))continue;
     if(IsInside(ShortcutTarget(file),installRoot))File.Delete(file);
    }catch{}
   }
  }
 }
 static void RemoveRegistry(){
  try{Registry.CurrentUser.DeleteSubKeyTree(registryAppKey,false);}catch{}
  string leaf=registryAppKey;int slash=leaf.LastIndexOf('\\');
  if(slash>=0)leaf=leaf.Substring(slash+1);
  try{Registry.CurrentUser.DeleteSubKeyTree(@"Software\Microsoft\Windows\CurrentVersion\Uninstall\"+leaf,false);}catch{}
 }
 static void CloseProcessesUnder(string root){
  Process current=Process.GetCurrentProcess();
  for(int round=0;round<2;round++){
   List<Process> list=new List<Process>();
   foreach(Process p in Process.GetProcesses()){
    if(p.Id==current.Id){p.Dispose();continue;}
    bool match=false;
    try{string path=p.MainModule.FileName;match=IsInside(path,root)||IsInside(path,appRoot);}catch{}
    if(match)list.Add(p);else p.Dispose();
   }
   if(list.Count==0)break;
   if(round==0){
    foreach(Process p in list){try{if(p.MainWindowHandle!=IntPtr.Zero)p.CloseMainWindow();}catch{}}
    DateTime end=DateTime.UtcNow.AddSeconds(7);
    while(DateTime.UtcNow<end){
     bool alive=false;
     foreach(Process p in list){try{if(!p.HasExited){alive=true;break;}}catch{}}
     if(!alive)break;
     Thread.Sleep(200);
    }
   }
   foreach(Process p in list){try{if(!p.HasExited)p.Kill();}catch{}}
   foreach(Process p in list){try{p.WaitForExit(5000);}catch{}p.Dispose();}
   Thread.Sleep(300);
  }
  current.Dispose();
 }
 static void WaitForApp(){
  if(waitPid>0){
   DateTime deadline=DateTime.UtcNow.AddSeconds(45);
   while(DateTime.UtcNow<deadline){
    try{using(Process p=Process.GetProcessById(waitPid)){if(p.HasExited)break;}}catch{break;}
    Thread.Sleep(200);
   }
  }
  CloseProcessesUnder(installRoot);
 }
 static void DeleteInstall(){
  List<string> targets=new List<string>();
  try{
   if(Directory.Exists(installRoot)){
    foreach(string dir in Directory.GetDirectories(installRoot)){
     string name=Path.GetFileName(dir);
     System.Version parsed;
     if(name.StartsWith(".staging-",StringComparison.OrdinalIgnoreCase)||name.StartsWith(".voxora-update-",StringComparison.OrdinalIgnoreCase)||name.StartsWith(".voxora-update-backup-",StringComparison.OrdinalIgnoreCase))targets.Add(dir);
     else if(System.Version.TryParse(name,out parsed)&&IsCompleteInstall(dir))targets.Add(dir);
     else if(String.Equals(name,"Downloads",StringComparison.OrdinalIgnoreCase)&&IsOnlyCache(dir))targets.Add(dir);
    }
   }
  }catch{}
  bool hasRoot=false;
  foreach(string t in targets)if(String.Equals(t.TrimEnd(Path.DirectorySeparatorChar),appRoot.TrimEnd(Path.DirectorySeparatorChar),StringComparison.OrdinalIgnoreCase))hasRoot=true;
  if(!hasRoot)targets.Insert(0,appRoot);
  foreach(string target in targets){
   if(!DeleteTree(target))errors.Add(target);
  }
  try{
   string cacheDir=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Voxora-downloads");
   if(Directory.Exists(cacheDir)&&IsOnlyCache(cacheDir)&&!DeleteTree(cacheDir))errors.Add(cacheDir);
  }catch{}
  try{
   if(Directory.Exists(installRoot)&&Directory.GetFileSystemEntries(installRoot).Length==0&&String.Equals(Path.GetFileName(installRoot.TrimEnd(Path.DirectorySeparatorChar)),"Voxora",StringComparison.OrdinalIgnoreCase))Directory.Delete(installRoot,false);
  }catch{}
 }
 static void Work(){
  try{WaitForApp();}catch{}
  DeleteInstall();
  try{RemoveShortcuts();}catch{}
  try{RemoveRegistry();}catch{}
  if(purge){
   if(!IsSafeDataDir(dataDir))errors.Add(dataDir+" ("+L("données protégées","protected data","geschützte Daten","datos protegidos")+")");
   else if(Directory.Exists(dataDir)||File.Exists(dataDir)){
    if(!DeleteTree(dataDir))errors.Add(dataDir);
   }
   try{
    if(Directory.Exists(installRoot)&&Directory.GetFileSystemEntries(installRoot).Length==0&&String.Equals(Path.GetFileName(installRoot.TrimEnd(Path.DirectorySeparatorChar)),"Voxora",StringComparison.OrdinalIgnoreCase))Directory.Delete(installRoot,false);
   }catch{}
  }
  if(Directory.Exists(appRoot)&&!errors.Contains(appRoot))errors.Add(appRoot);
  if(purge&&Directory.Exists(dataDir)&&!errors.Contains(dataDir)&&!errors.Exists(e=>e.StartsWith(dataDir+" ",StringComparison.OrdinalIgnoreCase)))errors.Add(dataDir);
 }
 static string BuildMessage(bool success){
  if(success){
   if(purge)return L("Voxora a été désinstallé. Vos réglages et modèles ont été supprimés.","Voxora has been uninstalled. Your settings and models were deleted.","Voxora wurde deinstalliert. Deine Einstellungen und Modelle wurden gelöscht.","Voxora se ha desinstalado. Tus ajustes y modelos se han eliminado.");
   return L("Voxora a été désinstallé.\n\nVos réglages et modèles sont conservés dans :\n"+dataDir+"\n\nVous pourrez les retrouver en réinstallant Voxora.","Voxora has been uninstalled.\n\nYour settings and models are kept in:\n"+dataDir+"\n\nThey will be reused when you install Voxora again.","Voxora wurde deinstalliert.\n\nDeine Einstellungen und Modelle bleiben erhalten in:\n"+dataDir+"\n\nSie werden bei einer erneuten Installation von Voxora wiederverwendet.","Voxora se ha desinstalado.\n\nTus ajustes y modelos se conservan en:\n"+dataDir+"\n\nSe reutilizarán al volver a instalar Voxora.");
  }
  return L("La désinstallation est incomplète. Fermez Voxora puis réessayez.\n\nFichiers restants :","The uninstall is incomplete. Close Voxora and try again.\n\nRemaining files:","Die Deinstallation ist unvollständig. Schließe Voxora und versuche es erneut.\n\nVerbleibende Dateien:","La desinstalación está incompleta. Cierra Voxora e inténtalo de nuevo.\n\nArchivos restantes:")+"\n"+String.Join("\n",errors.ToArray());
 }
 static void WriteResult(bool success){
  if(resultPath.Length==0)return;
  try{File.WriteAllText(resultPath,(success?"ok":"failed")+"\n"+String.Join("\n",errors.ToArray()));}catch{}
 }
 static void ScheduleSelfDelete(){
  try{
   string exe=Path.GetFullPath(Application.ExecutablePath);
   string temp=Path.GetFullPath(Path.GetTempPath());
   if(!IsInside(exe,temp))return;
   ProcessStartInfo info=new ProcessStartInfo("cmd.exe","/c timeout /t 2 /nobreak >nul & del /f /q \""+exe+"\"");
   info.UseShellExecute=false;info.CreateNoWindow=true;info.WindowStyle=ProcessWindowStyle.Hidden;
   Process.Start(info);
  }catch{}
 }
 static int AskChoice(){
  ChoiceForm form=new ChoiceForm();
  form.ShowDialog();
  if(form.Choice<0)return -1;
  return form.Choice;
 }
 [STAThread] static int Main(string[] args){
  try{
   Application.EnableVisualStyles();Application.SetCompatibleTextRenderingDefault(false);
   if(!ParseArgs(args)){
    if(!silent)MessageBox.Show(L("Dossier Voxora introuvable.","Voxora folder not found.","Voxora-Ordner nicht gefunden.","No se encuentra la carpeta de Voxora."),"Voxora",MessageBoxButtons.OK,MessageBoxIcon.Warning);
    return 2;
   }
   if(appRoot.Length==0){
    ResolveStandalone();
    if(appRoot.Length==0){
     if(!silent)MessageBox.Show(L("Voxora introuvable dans ce dossier.","Voxora was not found in this folder.","Voxora wurde in diesem Ordner nicht gefunden.","No se encontró Voxora en esta carpeta."),"Voxora",MessageBoxButtons.OK,MessageBoxIcon.Warning);
     return 2;
    }
   }
   if(!File.Exists(Path.Combine(appRoot,"Voxora.exe"))||!File.Exists(Path.Combine(appRoot,"desktop.py"))){
    if(!silent)MessageBox.Show(L("Ce dossier n’est pas une installation complète de Voxora.","This folder is not a complete Voxora installation.","Dieser Ordner ist keine vollständige Voxora-Installation.","Esta carpeta no es una instalación completa de Voxora."),"Voxora",MessageBoxButtons.OK,MessageBoxIcon.Warning);
    return 2;
   }
   if(!modeGiven){
    if(silent)return 2;
    int choice=AskChoice();
    if(choice<0)return 0;
    purge=choice==1;modeGiven=true;
   }
   if(IsInside(Application.ExecutablePath,installRoot))return Relaunch();
   errors.Clear();
   bool success=false;
   if(silent)Work();
   else{
    ProgressForm progress=new ProgressForm(L("Désinstallation de Voxora…","Uninstalling Voxora…","Voxora wird deinstalliert…","Desinstalando Voxora…"));
    Thread worker=new Thread(new ThreadStart(Work));worker.IsBackground=true;worker.Start();
    progress.Shown+=(s,e)=>{while(worker.IsAlive){Application.DoEvents();Thread.Sleep(25);}progress.Close();};
    progress.ShowDialog();
    worker.Join();
   }
   success=errors.Count==0;
   string message=BuildMessage(success);
   if(!silent)MessageBox.Show(message,"Voxora",MessageBoxButtons.OK,success?MessageBoxIcon.Information:MessageBoxIcon.Warning);
   WriteResult(success);
   ScheduleSelfDelete();
   return success?0:1;
  }catch(Exception error){
   errors.Add(error.Message);
   WriteResult(false);
   if(!silent)MessageBox.Show(L("La désinstallation a échoué : ","The uninstall failed: ","Die Deinstallation ist fehlgeschlagen: ","La desinstalación ha fallado: ")+error.Message,"Voxora",MessageBoxButtons.OK,MessageBoxIcon.Error);
   return 1;
  }
 }
}
class ChoiceForm : Form {
 public int Choice=-1;
 public ChoiceForm(){
  Text=Pick("Désinstaller Voxora","Uninstall Voxora","Voxora deinstallieren","Desinstalar Voxora");Font=new Font("Segoe UI",9.5f);BackColor=Color.FromArgb(24,25,39);ForeColor=Color.FromArgb(241,237,250);
  ClientSize=new Size(580,330);FormBorderStyle=FormBorderStyle.FixedDialog;MaximizeBox=false;MinimizeBox=false;StartPosition=FormStartPosition.CenterScreen;
  try{Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);}catch{}
  Label heading=new Label();heading.Text=Text;heading.Font=new Font("Segoe UI",16,FontStyle.Bold);heading.SetBounds(24,18,530,36);heading.BackColor=Color.Transparent;Controls.Add(heading);
  Label text=new Label();text.Text=Pick("Voxora va être fermé, puis supprimé de cet ordinateur.\n\nChoisissez ce que vous voulez faire de vos réglages et de vos modèles :","Voxora will close, then be removed from this computer.\n\nChoose what to do with your settings and models:","Voxora wird geschlossen und dann von diesem Computer entfernt.\n\nWähle, was mit deinen Einstellungen und Modellen geschehen soll:","Voxora se cerrará y se eliminará de este equipo.\n\nElige qué hacer con tus ajustes y modelos:");text.SetBounds(24,58,532,66);text.BackColor=Color.Transparent;text.ForeColor=Color.FromArgb(210,205,225);Controls.Add(text);
  Label pathLabel=new Label();pathLabel.Text=Pick("Réglages et modèles : ","Settings and models: ","Einstellungen und Modelle: ","Ajustes y modelos: ")+Uninstaller.dataDir;pathLabel.SetBounds(24,124,532,20);pathLabel.AutoEllipsis=true;pathLabel.ForeColor=Color.FromArgb(151,145,174);pathLabel.Font=new Font("Segoe UI",8.5f);pathLabel.BackColor=Color.Transparent;Controls.Add(pathLabel);
  RadioButton keepOption=new RadioButton();keepOption.Text=Pick("Garder les réglages et les modèles\nL’application est supprimée. Vos réglages, modèles et voix téléchargées restent pour une prochaine installation.","Keep settings and models\nThe application is removed. Your settings, models and downloaded voices stay for a future installation.","Einstellungen und Modelle behalten\nDie Anwendung wird entfernt. Einstellungen, Modelle und heruntergeladene Stimmen bleiben für eine spätere Installation erhalten.","Conservar ajustes y modelos\nSe elimina la aplicación. Tus ajustes, modelos y voces descargadas se conservan para una próxima instalación.");keepOption.SetBounds(24,152,532,54);keepOption.AutoSize=false;keepOption.Checked=true;keepOption.BackColor=Color.Transparent;keepOption.ForeColor=Color.FromArgb(241,237,250);keepOption.UseMnemonic=false;Controls.Add(keepOption);
  RadioButton purgeOption=new RadioButton();purgeOption.Text=Pick("Supprimer aussi les réglages et les modèles\nL’application, les réglages, les modèles et les voix téléchargées sont supprimés. Cette action est définitive.","Delete settings and models too\nThe application, settings, models and downloaded voices are removed. This cannot be undone.","Einstellungen und Modelle ebenfalls löschen\nAnwendung, Einstellungen, Modelle und heruntergeladene Stimmen werden gelöscht. Dies kann nicht rückgängig gemacht werden.","Eliminar también los ajustes y modelos\nSe eliminan la aplicación, los ajustes, los modelos y las voces descargadas. Esta acción es definitiva.");purgeOption.SetBounds(24,212,532,54);purgeOption.AutoSize=false;purgeOption.BackColor=Color.Transparent;purgeOption.ForeColor=Color.FromArgb(241,237,250);purgeOption.UseMnemonic=false;Controls.Add(purgeOption);
  Button cancel=new Button();cancel.Text=Pick("Annuler","Cancel","Abbrechen","Cancelar");cancel.SetBounds(354,284,92,32);cancel.DialogResult=DialogResult.Cancel;cancel.FlatStyle=FlatStyle.Flat;cancel.BackColor=Color.FromArgb(38,39,55);cancel.ForeColor=Color.FromArgb(241,237,250);cancel.FlatAppearance.BorderColor=Color.FromArgb(75,72,95);Controls.Add(cancel);
  Button remove=new Button();remove.Text=Pick("Désinstaller","Uninstall","Deinstallieren","Desinstalar");remove.SetBounds(454,284,102,32);remove.FlatStyle=FlatStyle.Flat;remove.BackColor=Color.FromArgb(186,154,245);remove.ForeColor=Color.FromArgb(25,19,40);remove.FlatAppearance.BorderSize=0;remove.Font=new Font("Segoe UI",9.5f,FontStyle.Bold);remove.Click+=(s,e)=>{Choice=purgeOption.Checked?1:0;Close();};Controls.Add(remove);
  CancelButton=cancel;
 }
 static string Pick(string fr,string en,string de,string es){return new string[]{fr,en,de,es}[Uninstaller.lang];}
}
class ProgressForm : Form {
 public ProgressForm(string text){
  Text="Voxora";ClientSize=new Size(420,120);FormBorderStyle=FormBorderStyle.FixedDialog;MaximizeBox=false;MinimizeBox=false;ControlBox=false;StartPosition=FormStartPosition.CenterScreen;BackColor=Color.FromArgb(24,25,39);ForeColor=Color.FromArgb(241,237,250);Font=new Font("Segoe UI",10);
  try{Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);}catch{}
  Label label=new Label();label.Text=text;label.SetBounds(22,22,376,28);label.BackColor=Color.Transparent;Controls.Add(label);
  ProgressBar bar=new ProgressBar();bar.Style=ProgressBarStyle.Marquee;bar.MarqueeAnimationSpeed=30;bar.SetBounds(22,62,376,16);Controls.Add(bar);
 }
}
