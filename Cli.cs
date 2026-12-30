using System;
using System.IO;
using System.Linq;
using System.Text;
using System.Threading;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Web.Script.Serialization;

[assembly:System.Reflection.AssemblyProduct("Dadbazip CLI")]
[assembly:System.Reflection.AssemblyVersion("0.7.0.0")]
[assembly:System.Reflection.AssemblyInformationalVersion("0.7.0-rc.3")]

static class Cli {
 const string Help=@"Dadbazip CLI 0.7.0-rc.3  |  Windows x64
  Dadbazip.Cli.exe destinations
  Dadbazip.Cli.exe extract (--to DIR | --name LABEL | --id ID)
      [--use-saved] [--full-path] [--recycle] ARCHIVE [ARCHIVE ...]
Absolute local paths only. DIR must exist. ZIP, 7z and RAR.
Commands return JSON (schema 1). Output names are relative to the destination
unless --full-path is set. Stop on first problem. Ctrl+C cancels.
--use-saved tries current-user DPAPI entries. No password arguments or prompts.
--recycle needs GUI consent too and exactly one input. Default: keep sources.
Exit 0 OK, 2 usage, 3 path/target, 4 archive, 5 password, 6 runtime,
7 inspect output/cleanup/recycle, 130 cancelled. See CLI.md.";
 static volatile bool cancelled;
 [DllImport("kernel32.dll")] static extern bool SetDefaultDllDirectories(uint flags);
 [DllImport("kernel32.dll")] static extern uint SetErrorMode(uint mode);
 [DllImport("HirakuCore.dll",CharSet=CharSet.Unicode,ExactSpelling=true)]
 static extern int recycle_quiet(string path,int length,[In]uint[] identity);

 sealed class Item {
  public int index;
  public string status="skipped",output,error,staging;
  public bool recycled;
 }
 sealed class Target {
  public string id,name;
  [ScriptIgnore] public string path;
 }
 sealed class Response {
  public int schema=1,exitCode;
  public string status="ok",error;
  public Target[] destinations;
  public Item[] items;
  public int Fail(int code,string reason,Item item=null){
   exitCode=code;error=reason;
   status=code==130?"cancelled":code==7?"warning":"error";
   if(item!=null){
    item.status=status;item.error=reason;
    if(item.index>0)status="partial";
   }
   return code;
  }
 }
 static string Id(string path){return Hiraku.DestinationId(path);}
 static Target TargetOf(string entry){
  string path=Hiraku.Destination(entry),label=Hiraku.AliasOf(entry).Trim();
  if(label.Length==0||label.Length>128||label.Any(Char.IsControl)||label.IndexOfAny(new[]{'\\','/',':','|'})>=0)label=null;
  return new Target{id=Id(path),name=label,path=path};
 }
 static bool Absolute(string p){
  if(String.IsNullOrEmpty(p)||p.Length<3||p.Length>=260||p[1]!=':'||p[2]!='\\'||
     "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz".IndexOf(p[0])<0||
     p.IndexOf(':',2)>=0||p.Contains("/")||p.Contains(@"\\")||p.Any(Char.IsControl))return false;
  return !p.Split('\\').Any(s=>s.EndsWith(".",StringComparison.Ordinal)||s.EndsWith(" ",StringComparison.Ordinal));
 }
 static int Move(string src,int n,uint[] id){
  // The continuation runs on a pool thread. Shell COM work requires an STA.
  int ok=0;
  var t=new Thread(new ThreadStart(delegate{
   try{if(!cancelled)ok=recycle_quiet(src,n,id);}catch{ok=0;}
  }));
  t.SetApartmentState(ApartmentState.STA);t.Start();t.Join();
  return ok;
 }
 static string Display(string path,bool full){
  return String.IsNullOrEmpty(path)?null:full?path:Path.GetFileName(path);
 }
 static int ProcessOne(Response r,Item item,string file,string dst,bool saved,bool recycle,bool full){
  if(cancelled)return r.Fail(130,"cancelled",item);
  Hiraku.Outcome result;
  try{
   result=Hiraku.Unattended(file,dst,()=>cancelled?1:0,Move,saved,recycle).GetAwaiter().GetResult();
  }catch{return r.Fail(6,"operation_failed",item);}
  item.output=Display(result.Published,full);
  item.staging=Display(result.Staging,full);
  item.recycled=result.Recycled;
  switch(result.Code){
   case 0:
    if(recycle&&!item.recycled)return r.Fail(7,result.Unverified?"verification_failed":
      result.Retained?"recycle_failed_retained":result.RecycleFailed?"recycle_unconfirmed":"recycle_skipped",item);
    item.status="ok";return 0;
   case 1:return r.Fail(4,"invalid_or_unsupported",item);
   case 2:return r.Fail(5,"password_required_or_invalid",item);
   case 3:return r.Fail(4,"unsafe_or_limit",item);
   case 5:return r.Fail(6,"io_or_collision",item);
   case 6:return r.Fail(130,"cancelled",item);
   case 7:return r.Fail(7,"inspect_staging",item);
   default:return r.Fail(6,"engine_error",item);
  }
 }
 static int Run(string[] args,Response r){
  const string usage="usage";
  bool list=args.Length==1&&args[0]=="destinations",saved=false,full=false,recycle=false;
  string mode=null,value=null;
  var files=new List<string>();
  if(!list){
   if(args.Length==0||args[0]!="extract")return r.Fail(2,usage);
   for(int i=1;i<args.Length;i++){
    string a=args[i];
    if(!a.StartsWith("-",StringComparison.Ordinal)){files.Add(a);continue;}
    if(files.Count!=0)return r.Fail(2,usage);
    if(a=="--use-saved"&&!saved)saved=true;
    else if(a=="--full-path"&&!full)full=true;
    else if(a=="--recycle"&&!recycle)recycle=true;
    else if((a=="--to"||a=="--name"||a=="--id")&&mode==null&&++i<args.Length){
     mode=a;value=args[i];
     if(String.IsNullOrWhiteSpace(value)||value.StartsWith("--",StringComparison.Ordinal))return r.Fail(2,usage);
    }else return r.Fail(2,usage);
   }
   if(mode==null||files.Count<1||files.Count>128||(recycle&&files.Count!=1))return r.Fail(2,usage);
  }
  Hiraku.LoadOptions();
  var targets=Hiraku.Folders.Select(TargetOf).ToArray();
  if(list){r.destinations=targets;return 0;}
  if(recycle&&!Hiraku.UnattendedConsent())return r.Fail(3,"recycle_disabled");
  string dst=value;
  if(mode!="--to"){
   var matches=targets.Where(t=>String.Equals(mode=="--id"?t.id:t.name,value,StringComparison.OrdinalIgnoreCase)).ToArray();
   if(matches.Length!=1)return r.Fail(3,matches.Length==0?"target_not_found":"ambiguous_target");
   dst=matches[0].path;
  }
  using(var core=File.OpenRead(Path.Combine(Hiraku.Home,"HirakuCore.dll")))
  using(var decoder=File.OpenRead(Path.Combine(Hiraku.Home,"7z.dll"))){
   Hiraku.CheckDecoder(decoder);
   if(!Hiraku.CoreReady())return r.Fail(6,"engine_error");
   if(!Absolute(dst)||!Hiraku.Available(dst))return r.Fail(3,"invalid_target");
   var unique=new HashSet<string>(StringComparer.OrdinalIgnoreCase);
   foreach(string f in files){
    if(!Absolute(f)||!Hiraku.Local(f)||!File.Exists(f))return r.Fail(3,"invalid_source");
    if(!unique.Add(f))return r.Fail(3,"duplicate_source");
   }
   r.items=files.Select((f,i)=>new Item{index=i}).ToArray();
   for(int i=0;i<files.Count;i++){
    int code=ProcessOne(r,r.items[i],files[i],dst,saved,recycle,full);
    if(code!=0)return code;
   }
  }
  return 0;
 }
 static int Main(string[] args){
  var result=new Response();
  try{
   SetErrorMode(0x8003);
   if(!SetDefaultDllDirectories(0xA00))throw new IOException();
   if(args.Length==1&&args[0]=="--help"){Console.WriteLine(Help);return 0;}
   Console.CancelKeyPress+=delegate(object sender,ConsoleCancelEventArgs e){e.Cancel=true;cancelled=true;};
   Run(args,result);
  }catch{result.Fail(6,"runtime_or_config");}
  try{
   // ASCII escapes are also valid UTF-8, even through legacy PowerShell.
   var json=new JavaScriptSerializer().Serialize(result);
   var line=new StringBuilder();
   foreach(char c in json){
    if(c>126)line.Append("\\u").Append(((int)c).ToString("x4"));else line.Append(c);
   }
   byte[] encoded=Encoding.ASCII.GetBytes(line.Append('\n').ToString());
   var output=Console.OpenStandardOutput();output.Write(encoded,0,encoded.Length);output.Flush();
   return result.exitCode;
  }catch{return 6;}
 }
}
