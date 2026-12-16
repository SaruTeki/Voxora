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
using System.Drawing.Drawing2D;
using System.Windows.Forms;
using System.Diagnostics;
using System.Reflection;
using Microsoft.Win32;
using System.Runtime.InteropServices;
using System.Security.Cryptography.X509Certificates;
[assembly: AssemblyTitle("Voxora Setup")]
[assembly: AssemblyDescription("Voxora Setup")]
[assembly: AssemblyProduct("Voxora")]
[assembly: AssemblyCompany("SaruTeki")]
[assembly: AssemblyCopyright("Copyright © 2026 SaruTeki")]
[assembly: AssemblyVersion("1.5.3.0")]
[assembly: AssemblyFileVersion("1.5.3.0")]
class Setup : Form {
 const string Version="1.5.3";
 const string PayloadUrl="https://github.com/SaruTeki/Voxora/releases/download/v1.5.3/Voxora-1.5.3-App-Windows.zip";
 const string PayloadHash="618da5f80c74158e8f8f86e6890ed8b31eccb67f6ac9b4e65633f035f527a2dd";
 const long PayloadFooterSize=56L;
 Label heading=new Label(),info=new Label(),details=new Label(),subtitle=new Label(),steps=new Label(),storageHeading=new Label(),storageBody=new Label(),footnote=new Label();
 AccentProgress progress=new AccentProgress();Button action=new Button(),pause=new Button();ComboBox locale=new ComboBox();
 TextBox installPath=new TextBox();Button browse=new Button();Label locationHeading=new Label();
 CheckBox shortcut=new CheckBox();CancellationTokenSource cancellation;bool running=false,installed=false,testRun=false;string payloadSource=Application.ExecutablePath;
 string installRoot=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Programs","Voxora");
 string destination;
 string dataDir=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Voxora");
 const long RequiredFreeBytes=7000000000L;
 string cache;
 int language=1;
 string T(string text){return text.Split('|')[language];}
 public Setup(){
  Text="Voxora Setup "+Version;ClientSize=new Size(780,Math.Min(760,Screen.PrimaryScreen.WorkingArea.Height-80));MinimumSize=new Size(796,Math.Min(700,Screen.PrimaryScreen.WorkingArea.Height-20));AutoScroll=true;AutoScrollMinSize=new Size(780,760);StartPosition=FormStartPosition.CenterScreen;
  try{using(var key=Registry.CurrentUser.OpenSubKey(@"Software\Voxora")){var saved=key==null?null:Convert.ToString(key.GetValue("InstallRoot"));if(!String.IsNullOrWhiteSpace(saved)&&Path.IsPathRooted(saved))installRoot=saved;}}catch{}
  SetLocations(installRoot);
  DoubleBuffered=true;BackColor=Color.FromArgb(16,17,27);ForeColor=Color.FromArgb(241,237,250);Font=new Font("Segoe UI",10);
  Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);
  var logo=new VoxoraLogo();logo.SetBounds(28,27,64,64);
  heading.SetBounds(108,24,430,48);heading.Text="Voxora";heading.Font=new Font("Segoe UI",28,FontStyle.Bold);
  subtitle.SetBounds(110,77,420,26);subtitle.ForeColor=Color.FromArgb(182,177,200);
  locale.SetBounds(576,43,176,32);locale.DropDownStyle=ComboBoxStyle.DropDownList;locale.FlatStyle=FlatStyle.Flat;locale.BackColor=Color.FromArgb(34,35,50);locale.ForeColor=ForeColor;locale.Items.AddRange(new object[]{"Français","English","Deutsch","Español"});
  string code=System.Globalization.CultureInfo.CurrentUICulture.TwoLetterISOLanguageName;language=code=="fr"?0:code=="de"?2:code=="es"?3:1;locale.SelectedIndex=language;
  var card=new RoundedCard();card.SetBounds(28,126,724,234);
  steps.SetBounds(22,18,680,27);steps.Font=new Font("Segoe UI",11,FontStyle.Bold);steps.ForeColor=Color.FromArgb(209,185,255);
  info.SetBounds(22,57,680,68);info.ForeColor=Color.FromArgb(230,225,242);
  progress.SetBounds(22,137,680,12);details.SetBounds(22,163,680,60);details.ForeColor=Color.FromArgb(178,173,196);details.Font=new Font("Segoe UI",9);
  card.Controls.AddRange(new Control[]{steps,info,progress,details});
  var location=new RoundedCard();location.SetBounds(28,378,724,88);
  locationHeading.SetBounds(22,12,680,24);locationHeading.Font=new Font("Segoe UI",10,FontStyle.Bold);
  installPath.SetBounds(22,44,505,26);installPath.ReadOnly=true;installPath.BorderStyle=BorderStyle.FixedSingle;installPath.BackColor=Color.FromArgb(34,35,50);installPath.ForeColor=ForeColor;
  browse.SetBounds(540,40,162,32);browse.FlatStyle=FlatStyle.Flat;browse.BackColor=Color.FromArgb(43,41,60);browse.ForeColor=ForeColor;browse.FlatAppearance.BorderColor=Color.FromArgb(75,72,95);
  browse.Click+=(s,e)=>ChooseFolder();location.Controls.AddRange(new Control[]{locationHeading,installPath,browse});
  var storage=new RoundedCard();storage.SetBounds(28,484,724,153);
  storageHeading.SetBounds(22,16,680,26);storageHeading.Font=new Font("Segoe UI",11,FontStyle.Bold);
  storageBody.SetBounds(22,49,680,92);storageBody.ForeColor=Color.FromArgb(193,187,209);storage.Controls.AddRange(new Control[]{storageHeading,storageBody});
  shortcut.SetBounds(30,650,710,30);shortcut.Checked=true;
  pause.SetBounds(390,702,145,38);action.SetBounds(550,702,202,38);
  action.BackColor=Color.FromArgb(186,154,245);action.ForeColor=Color.FromArgb(25,19,40);action.FlatStyle=FlatStyle.Flat;action.FlatAppearance.BorderSize=0;action.Font=new Font("Segoe UI",10,FontStyle.Bold);
  pause.BackColor=Color.FromArgb(38,39,55);pause.ForeColor=ForeColor;pause.FlatStyle=FlatStyle.Flat;pause.FlatAppearance.BorderColor=Color.FromArgb(75,72,95);
  footnote.SetBounds(30,702,340,38);footnote.ForeColor=Color.FromArgb(151,145,174);footnote.Font=new Font("Segoe UI",9);
  foreach(var label in new[]{heading,subtitle,steps,info,details,storageHeading,storageBody,footnote,locationHeading})label.BackColor=Color.Transparent;
  Controls.AddRange(new Control[]{logo,heading,subtitle,locale,card,location,storage,shortcut,pause,action,footnote});
  locale.SelectedIndexChanged+=(s,e)=>{language=locale.SelectedIndex;RefreshText();};
  action.Click+=async(s,e)=>{if(installed){StartVoxora();Close();return;}await Install();};
  pause.Click+=(s,e)=>{if(cancellation!=null){pause.Enabled=false;details.Text=T("Mise en pause…|Pausing…|Wird pausiert…|Pausando…");cancellation.Cancel();}};
  FormClosing+=(s,e)=>{if(running && cancellation!=null)cancellation.Cancel();};
  RefreshText();
 }
 [DllImport("dwmapi.dll")]static extern int DwmSetWindowAttribute(IntPtr handle,int attribute,ref int value,int size);
 protected override void OnHandleCreated(EventArgs e){base.OnHandleCreated(e);try{int enabled=1;DwmSetWindowAttribute(Handle,20,ref enabled,4);}catch{}}
 void RefreshText(){
  subtitle.Text=T("Installation pour Windows|Windows setup|Windows-Installation|Instalación para Windows")+" · "+Version;
  steps.Text=T("1. Télécharger    →    2. Installer    →    3. Choisir les modèles|1. Download    →    2. Install    →    3. Choose models|1. Herunterladen    →    2. Installieren    →    3. Modelle wählen|1. Descargar    →    2. Instalar    →    3. Elegir modelos");
  footnote.Text=T("Gratuit · Traitement local · Sans abonnement|Free · Local processing · No subscription|Kostenlos · Lokale Verarbeitung · Kein Abo|Gratis · Procesamiento local · Sin suscripción");
  locationHeading.Text=T("Dossier d’installation|Installation folder|Installationsordner|Carpeta de instalación");
  browse.Text=T("Parcourir…|Browse…|Durchsuchen…|Examinar…");installPath.Text=destination;
  RefreshStorage();
  if(!running&&!installed)info.Text=T("Installation pour votre compte Windows, sans droits administrateur. Le programme installe Voxora ; l’assistant vous aidera ensuite à choisir et télécharger vos modèles.|Installs for your Windows account without administrator rights. This program installs Voxora; its setup assistant then helps you choose and download your models.|Installation für dein Windows-Konto ohne Administratorrechte. Dieses Programm installiert Voxora; der Assistent hilft danach bei Auswahl und Download der Modelle.|Instala Voxora para tu cuenta de Windows sin permisos de administrador. Después, el asistente te ayudará a elegir y descargar los modelos.");
  shortcut.Text=T("Créer un raccourci sur le Bureau|Create a desktop shortcut|Desktop-Verknüpfung erstellen|Crear un acceso directo en el escritorio");
  pause.Text=T("Pause|Pause|Pause|Pausar");pause.Enabled=running;
  action.Text=installed?T("Ouvrir Voxora|Open Voxora|Voxora öffnen|Abrir Voxora"):T("Installer / reprendre|Install / resume|Installieren / fortsetzen|Instalar / reanudar");
  if(!running&&!installed)details.Text=T("Internet est nécessaire pour les modèles et, si nécessaire, pour le composant Microsoft WebView2. Plusieurs Go libres sont nécessaires.|Internet is required for models, and for Microsoft WebView2 if it is missing. Several GB of free disk space are required.|Internet ist für die Modelle und bei Bedarf für Microsoft WebView2 nötig. Mehrere GB freier Speicher sind erforderlich.|Se necesita internet para los modelos y, si falta, para Microsoft WebView2. Se necesitan varios GB de espacio libre.");
 }
 void SetLocations(string root){
  installRoot=Path.GetFullPath(root);destination=Path.Combine(installRoot,Version);
  string standard=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Programs","Voxora");
  if(String.Equals(installRoot.TrimEnd('\\'),standard.TrimEnd('\\'),StringComparison.OrdinalIgnoreCase)){
   dataDir=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Voxora");
   cache=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Voxora-downloads","Voxora-"+Version+".zip");
  }else{dataDir=Path.Combine(installRoot,"Data");cache=Path.Combine(installRoot,"Downloads","Voxora-"+Version+".zip");}
 }
 void ChooseFolder(){
  using(var dialog=new FolderBrowserDialog()){
   dialog.Description=T("Choisissez un emplacement pour Voxora.|Choose a location for Voxora.|Wähle einen Speicherort für Voxora.|Elige una ubicación para Voxora.");dialog.SelectedPath=Directory.Exists(installRoot)?installRoot:Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
   if(dialog.ShowDialog(this)!=DialogResult.OK)return;
   if(new Uri(dialog.SelectedPath).IsUnc){MessageBox.Show(this,T("Choisissez un disque local.|Choose a local drive.|Wähle ein lokales Laufwerk.|Elige una unidad local."),"Voxora");return;}
   string root=Path.GetFileName(dialog.SelectedPath.TrimEnd(Path.DirectorySeparatorChar)).Equals("Voxora",StringComparison.OrdinalIgnoreCase)?dialog.SelectedPath:Path.Combine(dialog.SelectedPath,"Voxora");
   SetLocations(root);installPath.Text=destination;RefreshStorage();
  }
 }
 void RefreshStorage(){
  storageHeading.Text=T("Espace disque à prévoir|Disk space needed|Benötigter Speicherplatz|Espacio en disco necesario");
  string free="?";
  try{var disk=new DriveInfo(Path.GetPathRoot(destination));free=(disk.AvailableFreeSpace/1000000000.0).ToString("0.0",System.Globalization.CultureInfo.GetCultureInfo(new[]{"fr-FR","en-US","de-DE","es-ES"}[language]))+(language==0?" Go":" GB");}catch{}
  storageBody.Text=T("Application installée ≈ 3,3 Go + modèles usuels ≈ 0,3 à 1,3 Go.\nFichier d’installation ≈ 1,77 Go · 7 Go libres requis pour installer.\nLes grands modèles peuvent demander plus d’espace.\nDisponible sur le disque : |Installed application ≈ 3.3 GB + typical models ≈ 0.3–1.3 GB.\nSetup file ≈ 1.77 GB · 7 GB free required for setup.\nLarger models may need more space.\nAvailable on this drive: |Installierte Anwendung ≈ 3,3 GB + übliche Modelle ≈ 0,3–1,3 GB.\nInstallationsdatei ≈ 1,77 GB · 7 GB frei für die Installation nötig.\nGrößere Modelle benötigen gegebenenfalls mehr Speicher.\nAuf dem Laufwerk verfügbar: |Aplicación instalada ≈ 3,3 GB + modelos habituales ≈ 0,3–1,3 GB.\nArchivo de instalación ≈ 1,77 GB · Se necesitan 7 GB libres para instalar.\nLos modelos más grandes pueden necesitar más espacio.\nDisponible en la unidad: ")+free;
 }
 static string Digest(string path){using(var f=File.OpenRead(path))using(var h=SHA256.Create())return BitConverter.ToString(h.ComputeHash(f)).Replace("-","").ToLowerInvariant();}
 public static async Task Fetch(string url,string target,string hash,Action<long,long> report,CancellationToken cancel){
  Directory.CreateDirectory(Path.GetDirectoryName(target));string part=target+".part";
  if(File.Exists(target)&&Digest(target)==hash)return;
  if(File.Exists(target))File.Delete(target);
  ServicePointManager.SecurityProtocol=SecurityProtocolType.Tls12;
  using(var client=new HttpClient()){client.Timeout=TimeSpan.FromSeconds(45);
#if TEST
   if(new Uri(url).AbsolutePath=="/headerslow")client.Timeout=TimeSpan.FromMilliseconds(250);
#endif
   Exception last=null;
   for(int attempt=0;attempt<4;attempt++){
    cancel.ThrowIfCancellationRequested();
    try{
     long offset=File.Exists(part)?new FileInfo(part).Length:0;
     using(var request=new HttpRequestMessage(HttpMethod.Get,url)){
      if(offset>0)request.Headers.Range=new RangeHeaderValue(offset,null);
      using(var response=await client.SendAsync(request,HttpCompletionOption.ResponseHeadersRead,cancel))using(var cancelResponse=cancel.Register(()=>response.Dispose())){
       if(response.StatusCode==HttpStatusCode.NotFound)throw new PayloadUnavailableException();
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
    }catch(PayloadUnavailableException){throw;}catch(OperationCanceledException){cancel.ThrowIfCancellationRequested();last=new IOException("Connection timed out; retry to resume.");}catch(Exception error){cancel.ThrowIfCancellationRequested();last=error;}
    await Task.Delay(1000*(attempt+1),cancel);
   }
   throw new IOException("Download interrupted; retry to resume.",last);
  }
 }
 public static void Extract(string archive,string stage,bool overwrite=false){
  using(var zip=ZipFile.OpenRead(archive))ExtractEntries(zip,stage,overwrite);
 }
 static void ExtractEntries(ZipArchive zip,string stage,bool overwrite=false){
  ExtractEntries(zip,stage,overwrite,null,CancellationToken.None);
 }
 static void ExtractEntries(ZipArchive zip,string stage,bool overwrite,Action<int,int> report,CancellationToken cancel){
  string prefix=Path.GetFullPath(stage)+Path.DirectorySeparatorChar;
  foreach(var entry in zip.Entries){
   string name=entry.FullName.Replace('/',Path.DirectorySeparatorChar);
   string path=Path.GetFullPath(Path.Combine(stage,name));
   if(!path.StartsWith(prefix,StringComparison.OrdinalIgnoreCase)||name.Contains(":"))throw new IOException("Unsafe archive path");
  }
  Directory.CreateDirectory(stage);
  int index=0,total=zip.Entries.Count;
  foreach(var entry in zip.Entries){
   cancel.ThrowIfCancellationRequested();
   string path=Path.GetFullPath(Path.Combine(stage,entry.FullName.Replace('/',Path.DirectorySeparatorChar)));
   if(entry.FullName.EndsWith("/")){Directory.CreateDirectory(path);}
   else{Directory.CreateDirectory(Path.GetDirectoryName(path));entry.ExtractToFile(path,overwrite);}
   index++;if(report!=null&&(index%100==0||index==total))report(index,total);
  }
 }
 static string ToHex(byte[] data){return BitConverter.ToString(data).Replace("-","").ToLowerInvariant();}
 static string Digest(Stream stream,long length){
  byte[] buffer=new byte[262144];long left=length;
  using(var hash=SHA256.Create()){
   while(left>0){
    int count=stream.Read(buffer,0,(int)Math.Min(buffer.Length,left));
    if(count<=0)throw new IOException("Unexpected end of setup payload.");
    hash.TransformBlock(buffer,0,count,null,0);left-=count;
   }
   hash.TransformFinalBlock(buffer,0,0);return ToHex(hash.Hash);
  }
 }
 static bool ReadFooter(string executable,out long offset,out long length,out byte[] hash){
  offset=0;length=0;hash=null;
  using(var file=File.OpenRead(executable)){
   if(file.Length<=PayloadFooterSize)return false;
   file.Seek(-PayloadFooterSize,SeekOrigin.End);
   byte[] footer=new byte[PayloadFooterSize];int read=0;
   while(read<footer.Length){int count=file.Read(footer,read,footer.Length-read);if(count<=0)return false;read+=count;}
   if(System.Text.Encoding.ASCII.GetString(footer,0,8)!="VOXORAP1")return false;
   long start=BitConverter.ToInt64(footer,8),size=BitConverter.ToInt64(footer,16);
   if(start<=0||size<=0||start+size+PayloadFooterSize!=file.Length)return false;
   offset=start;length=size;hash=new byte[32];Array.Copy(footer,24,hash,0,32);return true;
  }
 }
 static void VerifyEmbedded(string executable,long offset,long length,byte[] expected){
  using(var file=File.OpenRead(executable)){
   file.Position=offset;string digest=Digest(file,length),stored=ToHex(expected);
   if(digest!=stored||digest!=PayloadHash)throw new IOException("Setup payload verification failed.");
  }
 }
 static void ExtractEmbedded(string executable,long offset,long length,string stage,CancellationToken cancel,Action<int,int> report){
  using(var file=File.OpenRead(executable))
  using(var region=new RegionStream(file,offset,length))
  using(var zip=new ZipArchive(region,ZipArchiveMode.Read))ExtractEntries(zip,stage,false,report,cancel);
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
  Directory.CreateDirectory(Path.GetDirectoryName(cache));
  info.Text=T("Installation du composant Microsoft WebView2…|Installing Microsoft WebView2…|Microsoft WebView2 wird installiert…|Instalando Microsoft WebView2…");
  string installer=Path.Combine(Path.GetDirectoryName(cache),"MicrosoftEdgeWebview2Setup.exe");
  using(var client=new HttpClient()){client.Timeout=TimeSpan.FromMinutes(2);var data=await client.GetByteArrayAsync("https://go.microsoft.com/fwlink/p/?LinkId=2124703");if(data.Length>20*1024*1024)throw new IOException("Unexpected WebView2 bootstrapper size");File.WriteAllBytes(installer,data);}
  cancel.ThrowIfCancellationRequested();
  if(!TrustedMicrosoftFile(installer))throw new IOException("Microsoft WebView2 signature verification failed");
  using(var process=Process.Start(new ProcessStartInfo(installer,"/silent /install"){UseShellExecute=false,CreateNoWindow=true}))await Task.Run(()=>process.WaitForExit());
  if(!HasWebView())throw new IOException(T("WebView2 indisponible. Vérifiez la connexion puis réessayez.|WebView2 is unavailable. Check your connection and retry.|WebView2 nicht verfügbar. Verbindung prüfen und erneut versuchen.|WebView2 no está disponible. Revisa la conexión e inténtalo de nuevo."));
 }
 async Task Install(){
  if(running)return;running=true;cancellation=new CancellationTokenSource();action.Enabled=false;locale.Enabled=false;browse.Enabled=false;shortcut.Enabled=false;pause.Enabled=true;
  long offset,length;byte[] expected;bool embedded=ReadFooter(payloadSource,out offset,out length,out expected);
  details.Text=embedded?T("Vérification puis copie des fichiers. Vous pouvez mettre en pause.|Verifying then copying files. You can pause.|Dateien werden geprüft und kopiert. Pausieren ist möglich.|Verificando y copiando archivos. Puedes pausar."):T("Connexion au serveur…|Connecting to the server…|Verbindung zum Server…|Conectando con el servidor…");
  action.Text=T("Installation…|Installing…|Installation…|Instalando…");
  info.Text=embedded?T("Installation de Voxora…|Installing Voxora…|Voxora wird installiert…|Instalando Voxora…"):T("Téléchargement de Voxora… Vous pouvez mettre en pause et reprendre.|Downloading Voxora… You can pause and resume.|Voxora wird heruntergeladen… Pausieren und Fortsetzen ist möglich.|Descargando Voxora… Puedes pausar y reanudar.");
  string stage=Path.Combine(Path.GetDirectoryName(destination),".staging-"+Guid.NewGuid().ToString("N"));
  try{
   Directory.CreateDirectory(installRoot);
   string writeTest=Path.Combine(installRoot,".write-test-"+Guid.NewGuid().ToString("N"));using(var probe=new FileStream(writeTest,FileMode.CreateNew,FileAccess.Write,FileShare.None,1,FileOptions.DeleteOnClose)){}
   if(!Environment.Is64BitOperatingSystem)throw new IOException("Windows 64-bit is required.");
   var disk=new DriveInfo(Path.GetPathRoot(destination));
   long needed=RequiredFreeBytes;
   if(disk.AvailableFreeSpace<needed)throw new IOException(T("Espace libre insuffisant pour terminer. Go nécessaires : |Not enough free space to finish. GB needed: |Nicht genug Speicher zum Abschluss. Benötigte GB: |Espacio insuficiente para finalizar. GB necesarios: ")+(needed/1000000000.0).ToString("0.0"));
   await EnsureWebView(cancellation.Token);
   if(embedded){
    info.Text=T("Vérification et installation…|Verifying and installing…|Prüfen und installieren…|Verificando e instalando…");
    Action<int,int> report=(done,total)=>{
     if(IsDisposed)return;
     Action update=()=>{progress.Value=total>0?(int)Math.Min(100,done*100L/total):0;details.Text=(total>0?done*100/total:0)+" %";};
     try{if(IsHandleCreated)BeginInvoke(update);else update();}catch(ObjectDisposedException){}catch(InvalidOperationException){}
    };
    await Task.Run(()=>VerifyEmbedded(payloadSource,offset,length,expected));
    cancellation.Token.ThrowIfCancellationRequested();
    await Task.Run(()=>ExtractEmbedded(payloadSource,offset,length,stage,cancellation.Token,report));
   }else{
    await Fetch(PayloadUrl,cache,PayloadHash,(done,total)=>{if(IsDisposed)return;progress.Value=total>0?(int)Math.Min(100,done*100/total):0;details.Text=String.Format("{0:0.0} / {1:0.0} MB",done/1048576.0,total/1048576.0);},cancellation.Token);
    cancellation.Token.ThrowIfCancellationRequested();
    info.Text=T("Vérification et installation…|Verifying and installing…|Prüfen und installieren…|Verificando e instalando…");
    await Task.Run(()=>Extract(cache,stage));
   }
   cancellation.Token.ThrowIfCancellationRequested();pause.Enabled=false;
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
   if(!testRun){
    CreateShortcut(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Programs),"Voxora.lnk"));
    try{using(var key=Registry.CurrentUser.CreateSubKey(@"Software\Voxora"))key.SetValue("InstallRoot",installRoot);}catch{}
   }
   File.WriteAllText(Path.Combine(destination,"INSTALLATION-INFO.txt"),"Application: "+destination+Environment.NewLine+"Settings and models: "+dataDir+Environment.NewLine);
   if(!testRun&&shortcut.Checked)CreateShortcut(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory),"Voxora.lnk"));
   try{File.Delete(cache);}catch{}
   installed=true;RefreshStorage();progress.Value=100;info.Text=T("Voxora est installé. L’assistant de démarrage préparera vos langues et modèles.|Voxora is installed. The setup assistant will prepare your languages and models.|Voxora ist installiert. Der Assistent richtet Sprachen und Modelle ein.|Voxora está instalado. El asistente preparará tus idiomas y modelos.");details.Text=destination;
  }catch(PayloadUnavailableException){
   info.Text=T("Le fichier de cette version n’est pas encore disponible sur GitHub.|This version's file is not available on GitHub yet.|Die Datei dieser Version ist auf GitHub noch nicht verfügbar.|El archivo de esta versión todavía no está disponible en GitHub.");
   details.Text=T("La publication peut être en cours. Attendez la confirmation puis réessayez.|Publishing may still be in progress. Wait for confirmation, then retry.|Die Veröffentlichung läuft möglicherweise noch. Bestätigung abwarten und erneut versuchen.|La publicación puede estar en curso. Espera la confirmación e inténtalo de nuevo.");
  }catch(OperationCanceledException){details.Text=T("En pause. Cliquez sur Installer / reprendre pour continuer.|Paused. Click Install / resume to continue.|Pausiert. Zum Fortsetzen Installieren / fortsetzen wählen.|En pausa. Pulsa Instalar / reanudar para continuar.");}
  catch(Exception error){details.Text=T("Installation interrompue. Réessayez pour reprendre.|Installation interrupted. Try again to resume.|Installation unterbrochen. Zum Fortsetzen erneut versuchen.|Instalación interrumpida. Inténtalo de nuevo para reanudar.")+Environment.NewLine+error.Message;}
  finally{
   try{if(Directory.Exists(stage))Directory.Delete(stage,true);}catch{}
   running=false;action.Enabled=true;locale.Enabled=true;browse.Enabled=true;shortcut.Enabled=true;pause.Enabled=false;action.Text=installed?T("Ouvrir Voxora|Open Voxora|Voxora öffnen|Abrir Voxora"):T("Installer / reprendre|Install / resume|Installieren / fortsetzen|Instalar / reanudar");
  }
 }
 void CreateShortcut(string path){dynamic shell=Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell"));dynamic link=shell.CreateShortcut(path);link.TargetPath=Path.Combine(destination,"Voxora.exe");link.WorkingDirectory=destination;link.IconLocation=Path.Combine(destination,"icon.ico");link.Save();}
 void StartVoxora(){Process.Start(new ProcessStartInfo(Path.Combine(destination,"Voxora.exe")){WorkingDirectory=destination});}
 [STAThread] static void Main(string[] args){
#if TEST
  if(args.Length==3 && args[0]=="--cancel-test"){
   using(var stop=new CancellationTokenSource(250)){
    try{Fetch(args[1],args[2],"unused",(done,total)=>{},stop.Token).GetAwaiter().GetResult();throw new Exception("Cancellation ignored");}
    catch(OperationCanceledException){Console.WriteLine("Cancellation completed");return;}
   }
  }
  if(args.Length==3 && args[0]=="--install-test"){
   string root=Path.GetFullPath(args[2]);if(Directory.Exists(root))Directory.Delete(root,true);Directory.CreateDirectory(root);
   var form=new Setup();form.testRun=true;form.payloadSource=args[1];form.SetLocations(root);SynchronizationContext.SetSynchronizationContext(null);form.Install().GetAwaiter().GetResult();
   if(!form.installed)throw new Exception("Installation did not complete: "+form.info.Text+" | "+form.details.Text);
   if(!File.Exists(Path.Combine(form.destination,"Voxora.exe"))||!File.Exists(Path.Combine(form.destination,"python","python.exe")))throw new Exception("Installed application incomplete");
   File.WriteAllText(Path.Combine(root,"install-test.txt"),"passed "+form.destination);form.Dispose();return;
  }
  if(args.Length==3 && args[0]=="--cancel-install"){
   string root=Path.GetFullPath(args[2]);if(Directory.Exists(root))Directory.Delete(root,true);Directory.CreateDirectory(root);
   var form=new Setup();form.testRun=true;form.payloadSource=args[1];form.SetLocations(root);SynchronizationContext.SetSynchronizationContext(null);
   var trigger=new Thread(()=>{Thread.Sleep(12000);if(form.cancellation!=null)form.cancellation.Cancel();});trigger.IsBackground=true;trigger.Start();
   form.Install().GetAwaiter().GetResult();
   if(form.installed)throw new Exception("Cancellation did not stop installation");
   if(Directory.GetDirectories(root,".staging-*").Length!=0)throw new Exception("Staging folder left after cancel");
   File.WriteAllText(Path.Combine(root,"cancel-test.txt"),"passed");form.Dispose();return;
  }
  if(args.Length==2 && args[0]=="--folder-test"){
   var form=new Setup();form.SetLocations(args[1]);
   if(form.destination!=Path.Combine(Path.GetFullPath(args[1]),Version)||!form.dataDir.StartsWith(Path.GetFullPath(args[1]))||!form.cache.StartsWith(Path.GetFullPath(args[1])))throw new Exception("Custom location mismatch");
   Console.WriteLine("Custom application, model and cache locations passed");form.Dispose();return;
  }
  if(args.Length==2 && args[0]=="--verify-microsoft"){if(!TrustedMicrosoftFile(args[1]))throw new Exception("Microsoft signature invalid");Console.WriteLine("Microsoft signature verified");return;}
  if(args.Length==4){try{Fetch(args[0],args[1],args[2],(done,total)=>{},CancellationToken.None).GetAwaiter().GetResult();Extract(args[1],args[3]);Console.WriteLine("Installer download and extraction passed");}catch(PayloadUnavailableException){Console.WriteLine("Not available yet");Environment.ExitCode=3;}return;}
  if(args.Length==3&&args[0]=="--payload-test"){
   string result=Path.Combine(args[2],"payload-test.txt");
   try{
    long offset,length;byte[] expected;
    if(!ReadFooter(args[1],out offset,out length,out expected))throw new Exception("Embedded payload missing");
    VerifyEmbedded(args[1],offset,length,expected);
    string stage=Path.Combine(args[2],"stage");if(Directory.Exists(stage))Directory.Delete(stage,true);
    ExtractEmbedded(args[1],offset,length,stage,CancellationToken.None,null);
    if(!File.Exists(Path.Combine(stage,"Voxora","Voxora.exe"))||!File.Exists(Path.Combine(stage,"Voxora","python","python.exe"))||!File.Exists(Path.Combine(stage,"Voxora","journal.py")))throw new Exception("Incomplete application archive");
    File.WriteAllText(result,"passed "+length);
   }catch(Exception error){File.WriteAllText(result,"failed: "+error);Environment.ExitCode=1;}
   return;
  }
#endif
  Application.EnableVisualStyles();Application.SetCompatibleTextRenderingDefault(false);Application.Run(new Setup());
 }
}

class RoundedCard : Panel {
 public RoundedCard(){DoubleBuffered=true;BackColor=Color.FromArgb(16,17,27);}
 public static GraphicsPath Round(RectangleF r,float radius){var path=new GraphicsPath();float d=radius*2;path.AddArc(r.X,r.Y,d,d,180,90);path.AddArc(r.Right-d,r.Y,d,d,270,90);path.AddArc(r.Right-d,r.Bottom-d,d,d,0,90);path.AddArc(r.X,r.Bottom-d,d,d,90,90);path.CloseFigure();return path;}
 protected override void OnPaintBackground(PaintEventArgs e){e.Graphics.Clear(BackColor);e.Graphics.SmoothingMode=SmoothingMode.AntiAlias;using(var path=Round(new RectangleF(1,1,Width-3,Height-3),16))using(var fill=new LinearGradientBrush(ClientRectangle,Color.FromArgb(29,30,45),Color.FromArgb(24,25,39),90))using(var edge=new Pen(Color.FromArgb(61,58,79))){e.Graphics.FillPath(fill,path);e.Graphics.DrawPath(edge,path);}}
}
class AccentProgress : Control {
 int current;public int Value{get{return current;}set{current=Math.Max(0,Math.Min(100,value));Invalidate();}}
 public AccentProgress(){DoubleBuffered=true;BackColor=Color.FromArgb(27,28,42);}
 protected override void OnPaint(PaintEventArgs e){e.Graphics.SmoothingMode=SmoothingMode.AntiAlias;using(var track=RoundedCard.Round(new RectangleF(0,0,Width,Height),Height/2f))using(var brush=new SolidBrush(Color.FromArgb(57,53,75)))e.Graphics.FillPath(brush,track);if(current>0)using(var fill=RoundedCard.Round(new RectangleF(0,0,Math.Max(Height,Width*current/100f),Height),Height/2f))using(var brush=new LinearGradientBrush(ClientRectangle,Color.FromArgb(216,185,255),Color.FromArgb(159,119,231),0f))e.Graphics.FillPath(brush,fill);}
}
class VoxoraLogo : Control {
 public VoxoraLogo(){DoubleBuffered=true;}
 protected override void OnPaint(PaintEventArgs e){e.Graphics.SmoothingMode=SmoothingMode.AntiAlias;e.Graphics.ScaleTransform(Width/42f,Height/36f);using(var brush=new LinearGradientBrush(new Rectangle(0,0,42,36),Color.FromArgb(224,203,255),Color.FromArgb(156,115,237),45f)){
  e.Graphics.FillPolygon(brush,new PointF[]{new PointF(1,3),new PointF(11,3),new PointF(23,31),new PointF(13,31)});
  e.Graphics.FillPolygon(brush,new PointF[]{new PointF(18,3),new PointF(28,3),new PointF(22,17),new PointF(17,5)});
  e.Graphics.FillPolygon(brush,new PointF[]{new PointF(31,3),new PointF(41,3),new PointF(27,33),new PointF(16,33)});
 }}
}

class RegionStream : Stream {
 readonly FileStream inner;readonly long start,length;long position;
 public RegionStream(FileStream inner,long start,long length){this.inner=inner;this.start=start;this.length=length;}
 public override bool CanRead{get{return true;}}
 public override bool CanSeek{get{return true;}}
 public override bool CanWrite{get{return false;}}
 public override long Length{get{return length;}}
 public override long Position{get{return position;}set{if(value<0||value>length)throw new ArgumentOutOfRangeException("value");position=value;}}
 public override int Read(byte[] buffer,int offset,int count){
  if(position>=length)return 0;
  inner.Position=start+position;
  int read=inner.Read(buffer,offset,(int)Math.Min(count,length-position));
  position+=read;return read;
 }
 public override long Seek(long offset,SeekOrigin origin){
  long target=origin==SeekOrigin.Begin?offset:origin==SeekOrigin.Current?position+offset:length+offset;
  if(target<0||target>length)throw new IOException("Invalid payload seek.");
  position=target;return position;
 }
 public override void Flush(){}
 public override void SetLength(long value){throw new NotSupportedException();}
 public override void Write(byte[] buffer,int offset,int count){throw new NotSupportedException();}
}

class PayloadUnavailableException : IOException {}
