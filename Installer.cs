using System;
using System.IO;
using System.IO.Compression;
using System.Net;
using System.Net.Http;
using System.Net.Http.Headers;
using System.Security.Cryptography;
using System.Threading;
using System.Threading.Tasks;
using System.Drawing;
using System.Windows.Forms;
using System.Diagnostics;
using System.Reflection;
using Microsoft.Win32;
using System.Runtime.InteropServices;
using System.Security.Cryptography.X509Certificates;
[assembly: AssemblyTitle("Voxora Setup")]
[assembly: AssemblyVersion("1.5.0.0")]
class Setup : Form {
 const string Version="1.5.0";
 const string PayloadUrl="https://github.com/SaruTeki/Voxora/releases/download/v1.5.0/Voxora-1.5.0-App-Windows.zip";
 const string PayloadHash="44c4a17344b9b9182b7b42f80eedd6ecb191047ab894860c7f6e9834e971d9cb";
 Label heading=new Label(),info=new Label(),details=new Label();
 ProgressBar progress=new ProgressBar();Button action=new Button(),pause=new Button();ComboBox locale=new ComboBox();
 CheckBox shortcut=new CheckBox();CancellationTokenSource cancellation;bool running=false,installed=false;
 string destination=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Programs","Voxora",Version);
 string dataDir=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Voxora");
 string cache=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Voxora-downloads","Voxora-"+Version+".zip");
 int language=1;
 string T(string text){return text.Split('|')[language];}
 public Setup(){
  Text="Voxora Setup "+Version;ClientSize=new Size(650,390);MinimumSize=new Size(660,430);StartPosition=FormStartPosition.CenterScreen;
  BackColor=Color.FromArgb(20,21,32);ForeColor=Color.FromArgb(240,235,250);Font=new Font("Segoe UI",10);
  heading.SetBounds(28,26,430,45);heading.Text="Voxora "+Version;heading.Font=new Font("Segoe UI",24,FontStyle.Bold);
  locale.SetBounds(490,36,125,30);locale.DropDownStyle=ComboBoxStyle.DropDownList;locale.Items.AddRange(new object[]{"Français","English","Deutsch","Español"});
  string code=System.Globalization.CultureInfo.CurrentUICulture.TwoLetterISOLanguageName;language=code=="fr"?0:code=="de"?2:code=="es"?3:1;locale.SelectedIndex=language;
  info.SetBounds(30,93,585,83);details.SetBounds(30,195,585,57);progress.SetBounds(30,267,585,18);
  shortcut.SetBounds(30,300,380,30);shortcut.Checked=true;pause.SetBounds(290,342,125,34);action.SetBounds(430,342,185,34);
  action.BackColor=Color.FromArgb(186,154,245);action.ForeColor=Color.FromArgb(25,19,40);action.FlatStyle=FlatStyle.Flat;pause.FlatStyle=FlatStyle.Flat;
  Controls.AddRange(new Control[]{heading,locale,info,details,progress,shortcut,pause,action});
  locale.SelectedIndexChanged+=(s,e)=>{language=locale.SelectedIndex;RefreshText();};
  action.Click+=async(s,e)=>{if(installed){StartVoxora();Close();return;}await Install();};
  pause.Click+=(s,e)=>{if(cancellation!=null)cancellation.Cancel();};
  FormClosing+=(s,e)=>{if(running && cancellation!=null)cancellation.Cancel();};
  RefreshText();
 }
 void RefreshText(){
  if(!running&&!installed)info.Text=T("Installation pour votre compte Windows, sans droits administrateur. Le programme télécharge Voxora ; l’assistant vous aidera ensuite à choisir et télécharger vos modèles.|Installs for your Windows account without administrator rights. This program downloads Voxora; its setup assistant then helps you choose and download your models.|Installation für dein Windows-Konto ohne Administratorrechte. Dieses Programm lädt Voxora; der Assistent hilft danach bei Auswahl und Download der Modelle.|Instala Voxora para tu cuenta de Windows sin permisos de administrador. Después, el asistente te ayudará a elegir y descargar los modelos.");
  shortcut.Text=T("Créer un raccourci sur le Bureau|Create a desktop shortcut|Desktop-Verknüpfung erstellen|Crear un acceso directo en el escritorio");
  pause.Text=T("Pause|Pause|Pause|Pausar");pause.Enabled=running;
  action.Text=installed?T("Ouvrir Voxora|Open Voxora|Voxora öffnen|Abrir Voxora"):T("Installer / reprendre|Install / resume|Installieren / fortsetzen|Instalar / reanudar");
  if(!running&&!installed)details.Text=T("Les téléchargements interrompus sont conservés pour reprendre. Internet et plusieurs Go libres sont nécessaires.|Interrupted downloads are kept for resuming. Internet and several GB of free disk space are required.|Unterbrochene Downloads werden zum Fortsetzen gespeichert. Internet und mehrere GB freier Speicher sind nötig.|Las descargas interrumpidas se conservan para reanudarlas. Se necesitan internet y varios GB de espacio libre.");
 }
 static string Digest(string path){using(var f=File.OpenRead(path))using(var h=SHA256.Create())return BitConverter.ToString(h.ComputeHash(f)).Replace("-","").ToLowerInvariant();}
 public static async Task Fetch(string url,string target,string hash,Action<long,long> report,CancellationToken cancel){
  Directory.CreateDirectory(Path.GetDirectoryName(target));string part=target+".part";
  if(File.Exists(target)&&Digest(target)==hash)return;
  if(File.Exists(target))File.Delete(target);
  ServicePointManager.SecurityProtocol=SecurityProtocolType.Tls12;
  using(var client=new HttpClient()){client.Timeout=Timeout.InfiniteTimeSpan;
   Exception last=null;
   for(int attempt=0;attempt<4;attempt++){
    cancel.ThrowIfCancellationRequested();
    try{
     long offset=File.Exists(part)?new FileInfo(part).Length:0;
     using(var request=new HttpRequestMessage(HttpMethod.Get,url)){
      if(offset>0)request.Headers.Range=new RangeHeaderValue(offset,null);
      using(var response=await client.SendAsync(request,HttpCompletionOption.ResponseHeadersRead,cancel)){
       if(response.StatusCode==HttpStatusCode.RequestedRangeNotSatisfiable){
        if(File.Exists(part)&&Digest(part)==hash){File.Move(part,target);return;}if(File.Exists(part))File.Delete(part);continue;
       }
       response.EnsureSuccessStatusCode();long total;
       if(response.StatusCode==HttpStatusCode.PartialContent){var range=response.Content.Headers.ContentRange;if(range==null||range.From!=offset||!range.Length.HasValue)throw new IOException("Invalid download range");total=range.Length.Value;}
       else{offset=0;total=response.Content.Headers.ContentLength??0;}
       using(var input=await response.Content.ReadAsStreamAsync())using(var output=new FileStream(part,offset>0?FileMode.Append:FileMode.Create,FileAccess.Write,FileShare.None,262144,true)){
        byte[] buffer=new byte[262144];int count;long done=offset;report(done,total);
        while(true){
         using(var readTimeout=CancellationTokenSource.CreateLinkedTokenSource(cancel)){
          readTimeout.CancelAfter(45000);
          try{count=await input.ReadAsync(buffer,0,buffer.Length,readTimeout.Token);}catch(OperationCanceledException){cancel.ThrowIfCancellationRequested();throw new IOException("Download timed out; retry to resume");}
         }
         if(count==0)break;await output.WriteAsync(buffer,0,count,cancel);done+=count;report(done,total);
        }
        if(total>0&&done!=total)throw new IOException("Incomplete download");
       }
      }
     }
     cancel.ThrowIfCancellationRequested();
     if(Digest(part)!=hash){File.Delete(part);throw new IOException("Download verification failed");}
     File.Move(part,target);return;
    }catch(OperationCanceledException){throw;}catch(Exception error){last=error;}
    await Task.Delay(1000*(attempt+1),cancel);
   }
   throw new IOException("Download interrupted; retry to resume.",last);
  }
 }
 public static void Extract(string archive,string stage){
  string prefix=Path.GetFullPath(stage)+Path.DirectorySeparatorChar;
  using(var zip=ZipFile.OpenRead(archive)){
   foreach(var entry in zip.Entries){
    string name=entry.FullName.Replace('/',Path.DirectorySeparatorChar);
    string path=Path.GetFullPath(Path.Combine(stage,name));
    if(!path.StartsWith(prefix,StringComparison.OrdinalIgnoreCase)||name.Contains(":"))throw new IOException("Unsafe archive path");
   }
   Directory.CreateDirectory(stage);
   foreach(var entry in zip.Entries){
    string path=Path.GetFullPath(Path.Combine(stage,entry.FullName.Replace('/',Path.DirectorySeparatorChar)));
    if(entry.FullName.EndsWith("/")){Directory.CreateDirectory(path);continue;}
    Directory.CreateDirectory(Path.GetDirectoryName(path));entry.ExtractToFile(path,false);
   }
  }
 }
 static bool HasWebView(){
  foreach(RegistryHive hive in new[]{RegistryHive.CurrentUser,RegistryHive.LocalMachine})foreach(RegistryView view in new[]{RegistryView.Registry32,RegistryView.Registry64}){
   try{using(var key=RegistryKey.OpenBaseKey(hive,view).OpenSubKey(@"SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}")){
    string version=key==null?null:Convert.ToString(key.GetValue("pv"));if(!String.IsNullOrEmpty(version)&&version!="0.0.0.0")return true;
   }}catch{}
  }return false;
 }
 [StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)]struct TrustFile{public uint size;[MarshalAs(UnmanagedType.LPWStr)]public string path;public IntPtr handle,subject;}
 [StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)]struct TrustData{public uint size;public IntPtr policy,sip;public uint ui,revocation,choice;public IntPtr file;public uint state;public IntPtr stateData,url;public uint flags,context;}
 [DllImport("wintrust.dll",ExactSpelling=true,CharSet=CharSet.Unicode)]static extern int WinVerifyTrust(IntPtr window,[In]ref Guid action,[In]ref TrustData data);
 static bool TrustedMicrosoftFile(string path){
  TrustFile file=new TrustFile{size=(uint)Marshal.SizeOf(typeof(TrustFile)),path=path};IntPtr pointer=Marshal.AllocHGlobal(Marshal.SizeOf(typeof(TrustFile)));
  try{
   Marshal.StructureToPtr(file,pointer,false);TrustData data=new TrustData{size=(uint)Marshal.SizeOf(typeof(TrustData)),ui=2,choice=1,file=pointer,flags=0x1000};
   Guid action=new Guid("00AAC56B-CD44-11d0-8CC2-00C04FC295EE");if(WinVerifyTrust(IntPtr.Zero,ref action,ref data)!=0)return false;
   using(var certificate=new X509Certificate2(X509Certificate.CreateFromSignedFile(path)))return certificate.Subject.Contains("CN=Microsoft Corporation");
  }finally{Marshal.DestroyStructure(pointer,typeof(TrustFile));Marshal.FreeHGlobal(pointer);}
 }
 async Task EnsureWebView(CancellationToken cancel){
  if(HasWebView())return;
  info.Text=T("Installation du composant Microsoft WebView2…|Installing Microsoft WebView2…|Microsoft WebView2 wird installiert…|Instalando Microsoft WebView2…");
  string installer=Path.Combine(Path.GetDirectoryName(cache),"MicrosoftEdgeWebview2Setup.exe");
  using(var client=new HttpClient()){client.Timeout=TimeSpan.FromMinutes(2);var data=await client.GetByteArrayAsync("https://go.microsoft.com/fwlink/p/?LinkId=2124703");if(data.Length>20*1024*1024)throw new IOException("Unexpected WebView2 bootstrapper size");File.WriteAllBytes(installer,data);}
  cancel.ThrowIfCancellationRequested();
  if(!TrustedMicrosoftFile(installer))throw new IOException("Microsoft WebView2 signature verification failed");
  using(var process=Process.Start(new ProcessStartInfo(installer,"/silent /install"){UseShellExecute=false,CreateNoWindow=true}))await Task.Run(()=>process.WaitForExit());
  if(!HasWebView())throw new IOException(T("WebView2 indisponible. Vérifiez la connexion puis réessayez.|WebView2 is unavailable. Check your connection and retry.|WebView2 nicht verfügbar. Verbindung prüfen und erneut versuchen.|WebView2 no está disponible. Revisa la conexión e inténtalo de nuevo."));
 }
 async Task Install(){
  if(running)return;running=true;cancellation=new CancellationTokenSource();action.Enabled=false;locale.Enabled=false;shortcut.Enabled=false;pause.Enabled=true;
  info.Text=T("Téléchargement de Voxora… Vous pouvez mettre en pause et reprendre.|Downloading Voxora… You can pause and resume.|Voxora wird heruntergeladen… Pausieren und Fortsetzen ist möglich.|Descargando Voxora… Puedes pausar y reanudar.");
  string stage=Path.Combine(Path.GetDirectoryName(destination),".staging-"+Guid.NewGuid().ToString("N"));
  try{
   if(!Environment.Is64BitOperatingSystem)throw new IOException("Windows 64-bit is required.");
   var disk=new DriveInfo(Path.GetPathRoot(destination));if(disk.AvailableFreeSpace<7L*1024*1024*1024)throw new IOException(T("Au moins 7 Go libres sont nécessaires.|At least 7 GB free space is required.|Mindestens 7 GB freier Speicher nötig.|Se necesitan al menos 7 GB libres."));
   await EnsureWebView(cancellation.Token);
   await Fetch(PayloadUrl,cache,PayloadHash,(done,total)=>{if(IsDisposed)return;progress.Value=total>0?(int)Math.Min(100,done*100/total):0;details.Text=String.Format("{0:0.0} / {1:0.0} MB",done/1048576.0,total/1048576.0);},cancellation.Token);
   cancellation.Token.ThrowIfCancellationRequested();pause.Enabled=false;
   info.Text=T("Vérification et installation…|Verifying and installing…|Prüfen und installieren…|Verificando e instalando…");
   await Task.Run(()=>Extract(cache,stage));
   string ready=Path.Combine(stage,"Voxora");if(!File.Exists(Path.Combine(ready,"Voxora.exe"))||!File.Exists(Path.Combine(ready,"python","python.exe")))throw new IOException("Incomplete application archive");
   Directory.CreateDirectory(dataDir);File.WriteAllText(Path.Combine(ready,"data-location.txt"),dataDir);
   string settingsPath=Path.Combine(dataDir,"settings.json");
   if(!File.Exists(settingsPath))File.WriteAllText(settingsPath,"{\"interface_language\":\""+locale.Items[language].ToString()+"\"}");
   Directory.CreateDirectory(Path.GetDirectoryName(destination));
   if(Directory.Exists(destination)){
    // Preserve a previously installed same-version directory until the replacement succeeds.
    string backup=destination+".backup-"+Guid.NewGuid().ToString("N");Directory.Move(destination,backup);
    try{Directory.Move(ready,destination);}catch{Directory.Move(backup,destination);throw;}
   }else Directory.Move(ready,destination);
   CreateShortcut(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Programs),"Voxora.lnk"));
   if(shortcut.Checked)CreateShortcut(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory),"Voxora.lnk"));
   installed=true;progress.Value=100;info.Text=T("Voxora est installé. L’assistant de démarrage préparera vos langues et modèles.|Voxora is installed. The setup assistant will prepare your languages and models.|Voxora ist installiert. Der Assistent richtet Sprachen und Modelle ein.|Voxora está instalado. El asistente preparará tus idiomas y modelos.");details.Text=destination;
  }catch(OperationCanceledException){details.Text=T("En pause. Cliquez sur Installer / reprendre pour continuer.|Paused. Click Install / resume to continue.|Pausiert. Zum Fortsetzen Installieren / fortsetzen wählen.|En pausa. Pulsa Instalar / reanudar para continuar.");}
  catch(Exception error){details.Text=T("Installation interrompue. Réessayez pour reprendre.|Installation interrupted. Try again to resume.|Installation unterbrochen. Zum Fortsetzen erneut versuchen.|Instalación interrumpida. Inténtalo de nuevo para reanudar.")+Environment.NewLine+error.Message;}
  finally{running=false;action.Enabled=true;locale.Enabled=true;shortcut.Enabled=true;pause.Enabled=false;action.Text=installed?T("Ouvrir Voxora|Open Voxora|Voxora öffnen|Abrir Voxora"):T("Installer / reprendre|Install / resume|Installieren / fortsetzen|Instalar / reanudar");}
 }
 void CreateShortcut(string path){dynamic shell=Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell"));dynamic link=shell.CreateShortcut(path);link.TargetPath=Path.Combine(destination,"Voxora.exe");link.WorkingDirectory=destination;link.IconLocation=Path.Combine(destination,"icon.ico");link.Save();}
 void StartVoxora(){Process.Start(new ProcessStartInfo(Path.Combine(destination,"Voxora.exe")){WorkingDirectory=destination});}
 [STAThread] static void Main(string[] args){
#if TEST
  if(args.Length==2 && args[0]=="--verify-microsoft"){if(!TrustedMicrosoftFile(args[1]))throw new Exception("Microsoft signature invalid");Console.WriteLine("Microsoft signature verified");return;}
  if(args.Length==4){Fetch(args[0],args[1],args[2],(done,total)=>{},CancellationToken.None).GetAwaiter().GetResult();Extract(args[1],args[3]);Console.WriteLine("Installer download and extraction passed");return;}
#endif
  Application.EnableVisualStyles();Application.SetCompatibleTextRenderingDefault(false);Application.Run(new Setup());
 }
}
