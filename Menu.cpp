#include <windows.h>
#include <shobjidl.h>
#include <shlwapi.h>
#include <wrl.h>
#include <string>
#include <memory>
using namespace Microsoft::WRL;
using namespace std;
using Classic=RuntimeClassFlags<ClassicCom>;
static HINSTANCE instance;
static HRESULT program(wstring& path){
 wchar_t buf[32768];
 DWORD n=GetModuleFileNameW(instance,buf,32768);
 if(!n||n>=32768)return E_FAIL;
 path.assign(buf,n);path.resize(path.find_last_of(L'\\')+1);
 path+=L"Dadbazip.exe";return S_OK;
}
#include <vector>
#include <bcrypt.h>
struct Entry {int kind;wstring title,args;};
using Entries=vector<Entry>;
static wstring hashId(const string& input){
 BYTE hash[32];
 if(!BCRYPT_SUCCESS(BCryptHash(BCRYPT_SHA256_ALG_HANDLE,nullptr,0,
    (PUCHAR)input.data(),(ULONG)input.size(),hash,sizeof hash)))return {};
 const wchar_t* hex=L"0123456789abcdef";wstring id;
 for(int i=0;i<16;i++){id+=hex[hash[i]>>4];id+=hex[hash[i]&15];}
 return id;
}
static wstring display(const string& text){
 int n=MultiByteToWideChar(CP_UTF8,MB_ERR_INVALID_CHARS,text.data(),(int)text.size(),nullptr,0);
 if(n<=0)return {};
 wstring s(n,L' ');
 if(!MultiByteToWideChar(CP_UTF8,MB_ERR_INVALID_CHARS,text.data(),(int)text.size(),s.data(),n))return {};
 for(auto& c:s){
  if(c==L'&')c=L'＆';
  if(c<32||(c>=127&&c<=159)||(c>=0x2028&&c<=0x202e)||(c>=0x2066&&c<=0x2069))c=L' ';
 }
 if(s.size()>32){s.resize(31);if(IS_HIGH_SURROGATE(s.back()))s.pop_back();s+=L'…';}
 return s;
}
// A single bounded snapshot per enumeration. Never query destinations or unprotect credentials.
static Entries entries(){
 Entries here={{1,L"ここに解凍",L"--here"}};
 wstring file;if(FAILED(program(file)))return here;
 file.resize(file.find_last_of(L'\\')+1);file+=L"Hiraku.settings";
 unique_ptr<void,decltype(&CloseHandle)> h(CreateFileW(file.c_str(),GENERIC_READ,FILE_SHARE_READ|FILE_SHARE_DELETE,
  nullptr,OPEN_EXISTING,FILE_FLAG_OPEN_REPARSE_POINT,nullptr),CloseHandle);
 if(h.get()==INVALID_HANDLE_VALUE){h.release();return here;}
 BY_HANDLE_FILE_INFORMATION info={};
 if(!GetFileInformationByHandle(h.get(),&info)||info.nFileSizeHigh||info.nFileSizeLow>1048576||
    (info.dwFileAttributes&(FILE_ATTRIBUTE_REPARSE_POINT|FILE_ATTRIBUTE_DIRECTORY|FILE_ATTRIBUTE_OFFLINE)))return here;
 string raw(info.nFileSizeLow,' ');DWORD bytes=0;
 if(!ReadFile(h.get(),raw.data(),(DWORD)raw.size(),&bytes,nullptr)||bytes!=raw.size())return here;
 h.reset();
 size_t pos=raw.compare(0,3,"\xef\xbb\xbf")==0?3:0;
 bool recycle=false,open=true;
 vector<string> rows;
 while(pos<raw.size()){
  auto end=raw.find_first_of("\r\n",pos);
  size_t n=(end==string::npos?raw.size():end)-pos;
  if(n==9&&!raw.compare(pos,9,"Recycle=1"))recycle=true;
  if(n==6&&!raw.compare(pos,6,"Open=0"))open=false;
  if(n>=5&&!raw.compare(pos,5,"Path=")){
   if(rows.size()>=4096||n>33000)return here;
   rows.push_back(raw.substr(pos+5,n-5));
  }
  pos+=n+1;
 }
 if(!raw.empty())SecureZeroMemory(raw.data(),raw.size());
 if(rows.empty())return here;
 string version="Dadbazip/menu/1\n";version+=recycle?"1\n":"0\n";version+=open?"1\n":"0\n";
 for(auto& row:rows)version+=row+"\n";
 auto tag=hashId(version);if(tag.empty())return here;
 Entries all=here;
 vector<wstring> labels,leaves,ids;
 for(size_t i=0;i<rows.size()&&i<5;i++){
  auto& row=rows[i];auto bar=row.find('|');auto path=row.substr(0,bar);
  if(path.empty()||path.find('\0')!=string::npos)return here;
  auto id=hashId("Dadbazip/1\n"+path);if(id.empty())return here;
  auto shortPath=path.substr(0,path.find_last_not_of("\\/")+1);
  auto leaf=display(shortPath.substr(shortPath.find_last_of("\\/")+1));
  auto label=bar==string::npos?leaf:display(row.substr(bar+1));
  if(label.find_first_not_of(L" ")==wstring::npos)label=leaf;
  if(label.empty())return here;
  labels.push_back(label);leaves.push_back(leaf);ids.push_back(id);
 }
 for(size_t i=0;i<labels.size();i++){
  auto label=labels[i];
  for(size_t j=0;j<labels.size();j++)if(j!=i&&!_wcsicmp(labels[j].c_str(),label.c_str())){
   if(label!=leaves[i])label+=L"  ·  "+leaves[i];break;
  }
  all.push_back({int(i+2),to_wstring(i+1)+L"  "+label,L"--target-id "+ids[i]+L" "+tag});
 }
 if(rows.size()>5)all.push_back({7,L"その他の登録先…",L"--more-targets "+tag});
 return all;
}

static HRESULT command(IShellItemArray* items,const Entry& entry,wstring& exe,wstring& args){
 DWORD n=0;
 if(!items||FAILED(items->GetCount(&n))||!n||n>1024||FAILED(program(exe)))return E_INVALIDARG;
 // Mirror the app's per-user menu switch. No archive reads on menu open.
 bool saved=entry.kind>=2;
 args=L"\""+exe+L"\" "+entry.args;
 unsigned checked=0;
 for(DWORD i=0;i<n;i++){
  ComPtr<IShellItem> item;PWSTR raw=nullptr;
  if(FAILED(items->GetItemAt(i,&item))||FAILED(item->GetDisplayName(SIGDN_FILESYSPATH,&raw))||!raw)return E_INVALIDARG;
  unique_ptr<wchar_t,decltype(&CoTaskMemFree)> p(raw,CoTaskMemFree);
  SFGAOF flags=0;
  if(FAILED(item->GetAttributes(SFGAO_FOLDER|SFGAO_STREAM,&flags))||
     ((flags&SFGAO_FOLDER)&&!(flags&SFGAO_STREAM)))return E_INVALIDARG;
  if(!PathIsRootW(raw)&&iswalpha(raw[0])&&raw[1]==L':'&&raw[2]==L'\\'&&!wcspbrk(raw,L"\"\r\n")){
   auto ext=PathFindExtensionW(raw);
   unsigned bit=!_wcsicmp(ext,L".zip")?1:!_wcsicmp(ext,L".7z")?2:!_wcsicmp(ext,L".rar")?4:0;
   if(!bit)return E_INVALIDARG;
   if(!(checked&bit)){
    wstring key=L"Software\\Classes\\SystemFileAssociations\\"+wstring(ext)+L"\\shell\\HirakuTrial26"+(saved?L"Saved":L"Here");
    wchar_t owner[1024];DWORD size=sizeof owner;
    if(RegGetValueW(HKEY_CURRENT_USER,key.c_str(),L"Owner",RRF_RT_REG_SZ,nullptr,owner,&size)||_wcsicmp(owner,exe.c_str()))return E_ACCESSDENIED;
    checked|=bit;
   }
   args+=L" \"";args+=raw;args+=L"\"";
   if(args.size()>=32767)return E_INVALIDARG;
  }else return E_INVALIDARG;
 }
 return S_OK;
}
class Children;
class __declspec(uuid("7074775A-B191-4874-91A7-A13FB3F806E2")) Menu final : public RuntimeClass<Classic,IExplorerCommand>{
 Entry entry{0,L"Dadbazip",L"--here"};
public:
 Menu()=default;
 explicit Menu(const Entry& e):entry(e){}
 IFACEMETHODIMP GetTitle(IShellItemArray*,PWSTR* p) override {return SHStrDupW(entry.title.c_str(),p);}
 IFACEMETHODIMP GetIcon(IShellItemArray*,PWSTR* p) override try {
  *p=nullptr;wstring path;if(entry.kind||FAILED(program(path)))return E_NOTIMPL;
  return SHStrDupW((path+L",0").c_str(),p);
 }catch(...){return E_OUTOFMEMORY;}
 IFACEMETHODIMP GetToolTip(IShellItemArray*,PWSTR* p) override {*p=nullptr;return E_NOTIMPL;}
 IFACEMETHODIMP GetCanonicalName(GUID* p) override {*p=__uuidof(Menu);p->Data1+=entry.kind;return S_OK;}
 IFACEMETHODIMP GetState(IShellItemArray* a,BOOL,EXPCMDSTATE* p) override try{
  *p=ECS_HIDDEN;wstring exe,args;
  if(SUCCEEDED(command(a,entry,exe,args)))*p=ECS_ENABLED;
  return S_OK;
 }catch(...){return E_OUTOFMEMORY;}
 IFACEMETHODIMP Invoke(IShellItemArray* a,IBindCtx*) override try{
  if(!entry.kind)return E_NOTIMPL;
  wstring exe,args;HRESULT hr=command(a,entry,exe,args);if(FAILED(hr))return hr;
  STARTUPINFOW si={sizeof si};PROCESS_INFORMATION pi={};
  auto dir=exe.substr(0,exe.find_last_of(L'\\'));
  if(!CreateProcessW(exe.c_str(),args.data(),nullptr,nullptr,FALSE,0,nullptr,dir.c_str(),&si,&pi))return HRESULT_FROM_WIN32(GetLastError());
  CloseHandle(pi.hThread);CloseHandle(pi.hProcess);return S_OK;
 }catch(...){return E_OUTOFMEMORY;}
 IFACEMETHODIMP GetFlags(EXPCMDFLAGS* p) override {*p=entry.kind?ECF_DEFAULT:ECF_HASSUBCOMMANDS;return S_OK;}
 IFACEMETHODIMP EnumSubCommands(IEnumExplorerCommand** p) override;
};
class Children final: public RuntimeClass<Classic,IEnumExplorerCommand>{
 ULONG pos=0;
 shared_ptr<const Entries> list;
public:
 explicit Children(shared_ptr<const Entries> snapshot):list(snapshot){}
 IFACEMETHODIMP Next(ULONG n,IExplorerCommand** out,ULONG* fetched) override {
  if(!out||(!fetched&&n!=1))return E_POINTER;
  ULONG i=0;if(fetched)*fetched=0;
  try{
   while(pos<list->size()&&i<n){auto m=Make<Menu>((*list)[pos]);if(!m)throw bad_alloc();out[i++]=m.Detach();++pos;}
  }catch(...){while(i)out[--i]->Release();return E_OUTOFMEMORY;}
  if(fetched)*fetched=i;return i==n?S_OK:S_FALSE;
 }
 IFACEMETHODIMP Reset() override {pos=0;return S_OK;}
 IFACEMETHODIMP Skip(ULONG n) override {if(n>list->size()-pos){pos=(ULONG)list->size();return S_FALSE;}pos+=n;return S_OK;}
 IFACEMETHODIMP Clone(IEnumExplorerCommand** p) override {if(!p)return E_POINTER;auto c=Make<Children>(list);if(!c)return E_OUTOFMEMORY;c->pos=pos;*p=c.Detach();return S_OK;}
};
HRESULT Menu::EnumSubCommands(IEnumExplorerCommand** p) try {
 if(!p)return E_POINTER;*p=nullptr;if(entry.kind)return E_NOTIMPL;
 *p=Make<Children>(make_shared<const Entries>(entries())).Detach();return *p?S_OK:E_OUTOFMEMORY;
}catch(...){return E_OUTOFMEMORY;}
#pragma comment(linker,"/export:DllCanUnloadNow")
#pragma comment(linker,"/export:DllGetClassObject")
CoCreatableClass(Menu);
BOOL WINAPI DllMain(HINSTANCE mod,DWORD reason,LPVOID){if(reason==DLL_PROCESS_ATTACH)instance=mod;return TRUE;}
STDAPI DllGetClassObject(REFCLSID c,REFIID i,void** p){return Module<InProc>::GetModule().GetClassObject(c,i,p);}
STDAPI DllCanUnloadNow(){return Module<InProc>::GetModule().GetObjectCount()?S_FALSE:S_OK;}
