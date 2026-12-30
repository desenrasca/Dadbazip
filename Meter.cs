using System;
using System.IO;
using System.Drawing;
using System.Windows.Forms;
using System.Runtime.InteropServices;

partial class Hiraku {
 [DllImport("HirakuCore.dll",ExactSpelling=true)]
 static extern ulong extraction_bytes(out ulong total);
 sealed class Meter : IDisposable {
  readonly Hiraku owner;
  readonly Timer timer=new Timer{Interval=200};
  readonly int count;
  int index;
  string name;
  Form window;
  Panel bar;
  Label phase,amount,title;
  bool closed;
  // Delay only the window. Never hold extraction or completion for UI timing.
  readonly System.Diagnostics.Stopwatch elapsed=new System.Diagnostics.Stopwatch();
  int FirstTick {get{return owner.shellOnly?900:200;}}
  public Meter(Hiraku h,int n){
   owner=h; count=n;timer.Interval=FirstTick; timer.Tick+=delegate{Refresh();};
  }
  public void Next(int i,string file){
   index=i;name=Path.GetFileName(file);elapsed.Start();timer.Start();
  }
  public void Pause(){timer.Stop();if(window!=null)window.Hide();}
  public void Resume(){
   if(closed)return;
   elapsed.Restart();timer.Interval=FirstTick;timer.Start();
  }
  void Cancel(){
   owner.stop=true;owner.status.Text="中止しています…";
   if(phase!=null)phase.Text=owner.status.Text;
  }
  void Build(){
   window=new ReadyDialog{ShowInTaskbar=owner.shellOnly,MinimizeBox=false};
   Style(window,"Dadbazip  /  解凍の進捗",184);
   title=Put(window,new Label{UseMnemonic=false,Font=Strong,AutoEllipsis=true},"",22,18,485,28);
   phase=Put(window,new Label{ForeColor=Blue},"",22,57,310,26);
   amount=Put(window,new Label{TextAlign=ContentAlignment.TopRight,ForeColor=Muted},"",332,57,175,26);
   var track=Put(window,new Panel{BackColor=Rule},"",23,94,482,7);
   bar=Put(track,new Panel{BackColor=Blue},"",0,0,0,7);
   Put(window,new Label{ForeColor=Muted},"中止した場合、未処理の元書庫は残ります。",22,132,355,28);
   window.CancelButton=ActionButton(window,"中止",390,125,116,Cancel);
   window.FormClosing+=(s,e)=>{if(!closed){e.Cancel=true;Cancel();}};
  }
  void Refresh(){
   if(!owner.Busy||!owner.Enabled||owner.WindowState==FormWindowState.Minimized)return;
   ulong total,done=extraction_bytes(out total);
   int pct=total==0?0:(int)Math.Min(100UL,done*100/total);
   if(window==null||!window.Visible){
    // For the last archive, avoid a blink near completion; still allow
    // cancellation when verification takes longer than expected.
    if(owner.shellOnly){
     long ms=elapsed.ElapsedMilliseconds;
     if(ms<900 || (index==count-1 && pct>=70 && ms<1500)){
      timer.Interval=100;return;
     }
    }
    if(window==null)Build();
    timer.Interval=120;
   }
   title.Text=(index+1)+" / "+count+"     "+name;
   phase.Text=owner.stop?"中止しています…":total==0?"書庫を確認中":done>=total?"整合性を確認中":"解凍中    "+pct+"%";
   amount.Text=total==0?"":String.Format("{0:N1} / {1:N1} MiB",done/1048576d,total/1048576d);
   bar.Width=bar.Parent.ClientSize.Width*pct/100;
   if(!window.Visible){if(owner.shellOnly)window.Show();else window.Show(owner);}
  }
  public void Dispose(){closed=true;timer.Dispose();if(window!=null)window.Dispose();}
 }
}

