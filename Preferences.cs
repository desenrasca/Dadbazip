using System;
using System.IO;
using System.Linq;
using System.Threading;
using System.Collections.Generic;

partial class Hiraku {
 // Serialize cooperating windows. Never keep a lock across await or user input.
 static T Locked<T>(Func<T> body){
  using(var mutex=new Mutex(false,@"Global\HirakuTrial26.Config.033")){
   try{if(!mutex.WaitOne(5000))throw new IOException();}
   catch(AbandonedMutexException){}
   try{return body();}finally{mutex.ReleaseMutex();}
  }
 }
 public sealed class Conflict:IOException {}
 public sealed class OptionsData {
  public bool Open=true,Recycle,SingleConsent;
  public List<string> Paths=new List<string>(),Keys=new List<string>();
  public IEnumerable<string> Lines(){
   yield return Open?"Open=1":"Open=0";
   yield return Recycle?"Recycle=1":"Recycle=0";
   foreach(string x in Paths)yield return "Path="+x;
   foreach(string x in Keys)yield return "Key="+x;
  }
 }
 static OptionsData baseline=new OptionsData();
 static OptionsData ReadOptions(){
  var d=new OptionsData();
  string[] lines;
  try{lines=File.ReadAllLines(Config);}
  catch(FileNotFoundException){return d;}
  catch(DirectoryNotFoundException){return d;}
  d.SingleConsent=lines.Count(x=>x.TrimStart().StartsWith("Recycle",StringComparison.OrdinalIgnoreCase))==1 && lines.Contains("Recycle=1");
  foreach(string line in lines){
   if(line=="Open=0")d.Open=false;
   if(line=="Recycle=1")d.Recycle=true;
   if(line.StartsWith("Path=",StringComparison.Ordinal))d.Paths.Add(line.Substring(5));
   if(line.StartsWith("Key=",StringComparison.Ordinal))d.Keys.Add(line.Substring(4));
  }
  return d;
 }
 static void Adopt(OptionsData d){
  baseline=d;OpenAfter=d.Open;Bin=d.Recycle;Folders=d.Paths.ToList();Secrets=d.Keys.ToList();
 }
 public static void LoadOptions(){Adopt(Locked(ReadOptions));}
 static void Commit(OptionsData d){
  string tmp=Config+"."+Guid.NewGuid().ToString("N");
  bool mine=false;
  try{
   using(var f=new FileStream(tmp,FileMode.CreateNew,FileAccess.Write,FileShare.None)){
    mine=true;
    using(var w=new StreamWriter(f)){foreach(var line in d.Lines())w.WriteLine(line);w.Flush();f.Flush(true);}
   }
   if(File.Exists(Config))File.Replace(tmp,Config,null);else File.Move(tmp,Config);
   mine=false;
  }finally{if(mine)File.Delete(tmp);}
 }
 public static void SaveEditor(List<string> items,List<string> keys,bool bin){
  Locked(delegate{
   var d=ReadOptions();
   if(!d.Lines().SequenceEqual(baseline.Lines()))throw new Conflict();
   d.Paths=items.ToList();d.Keys=keys.ToList();d.Recycle=bin;
   Commit(d);Adopt(d);return true;
  });
 }
 public static void SaveOptions(){
  Locked(delegate{
   var d=ReadOptions();
   if(!baseline.Paths.SequenceEqual(Folders)||!baseline.Keys.SequenceEqual(Secrets)||baseline.Recycle!=Bin){
    if(!d.Lines().SequenceEqual(baseline.Lines()))throw new Conflict();
    d.Paths=Folders.ToList();d.Keys=Secrets.ToList();d.Recycle=Bin;
   }
   if(OpenAfter!=baseline.Open)d.Open=OpenAfter;
   Commit(d);Adopt(d);return true;
  });
 }
 static void Remember(Answer answer){
  string name=(answer.Name??"").Trim();
  string value=Seal(answer.Password)+(name.Length==0?"":"|"+Seal(name));
  Locked(delegate{
   var d=ReadOptions();
   if(menuEpoch!=null&&!MenuCurrent(d))throw new Conflict();
   if(d.Keys.Count>=32)throw new IOException();
   d.Keys.Add(value);Commit(d);
   Secrets=d.Keys.ToList();baseline.Keys=d.Keys;return true;
  });
 }
 public static int TrackSelection(int selected,int from,int to){
  if(from<0)return selected;
  if(selected==from)return to;
  if(to<0)return selected>from?selected-1:selected;
  return selected==to?from:selected;
 }
 void ReloadTargets(bool read){
  string previous=target.SelectedIndex>=0?Destination(Folders[target.SelectedIndex]):null;
  if(read)LoadOptions();else SaveOptions();
  Targets();if(previous!=null)target.SelectedIndex=Folders.FindIndex(x=>String.Equals(previous,Destination(x),StringComparison.OrdinalIgnoreCase));
  open.Checked=OpenAfter;
 }
}
