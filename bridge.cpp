#include <windows.h>
#include <initializer_list>
#include <mutex>
#include <shobjidl.h>
#include <shlobj.h>
#include <sherrors.h>
#include "sdk/CPP/Common/MyInitGuid.h"
#include "sdk/CPP/7zip/Archive/IArchive.h"
#include "sdk/CPP/7zip/IPassword.h"
#include "sdk/CPP/7zip/PropID.h"

extern "C" int plan(void*,const wchar_t*,unsigned,int,UInt64);
extern "C" int begin_item(void*,unsigned);
extern "C" int push_bytes(void*,const void*,unsigned);
extern "C" int finish_item(void*);
extern "C" int stopped(void*);
#define HR HRESULT STDMETHODCALLTYPE
// Stack lifetime extends through Close and Release. The input handle is owned by Rust.
struct Streams final : IInStream, IArchiveOpenCallback, IArchiveExtractCallback,
                       ICryptoGetTextPassword, ISequentialOutStream {
 std::recursive_mutex gate;
 HANDLE file; void* state; const wchar_t* password; bool requested=false, openFailed=false;
 Int32 operation=-1;
 HR QueryInterface(REFIID i,void** p) noexcept override {
  *p=nullptr;
  if(i==IID_IUnknown || i==IID_IInStream || i==IID_ISequentialInStream)*p=(IInStream*)this;
  if(i==IID_ICryptoGetTextPassword)*p=(ICryptoGetTextPassword*)this;
  if(i==IID_ISequentialOutStream)*p=(ISequentialOutStream*)this;
  return *p?S_OK:E_NOINTERFACE;
 }
 ULONG STDMETHODCALLTYPE AddRef() noexcept override{return 2;}
 ULONG STDMETHODCALLTYPE Release() noexcept override{return 1;}
 HR check(){std::lock_guard<std::recursive_mutex> lock(gate);return stopped(state)?E_ABORT:S_OK;}
 HR Read(void* p,UInt32 n,UInt32* got) noexcept override {
  DWORD k=0; BOOL ok=ReadFile(file,p,n,&k,nullptr); if(got)*got=k;return ok?check():E_FAIL;
 }
 HR Seek(Int64 d,UInt32 mode,UInt64* pos) noexcept override {
  LARGE_INTEGER a,b;a.QuadPart=d;
  if(!SetFilePointerEx(file,a,&b,mode))return E_FAIL;
  if(pos)*pos=b.QuadPart;return S_OK;
 }
 HR CryptoGetTextPassword(BSTR* p) noexcept override {
  requested=true;if(!password)return E_ABORT;
  *p=SysAllocString(password);return *p?S_OK:E_OUTOFMEMORY;
 }
 HR SetTotal(const UInt64*,const UInt64*) noexcept override{return check();}
 HR SetCompleted(const UInt64*,const UInt64*) noexcept override{return check();}
 HR SetCompleted(const UInt64*) noexcept override{return check();}
 HR SetTotal(UInt64) noexcept override{return check();}
 HR GetStream(UInt32 i,ISequentialOutStream** o,Int32 mode) noexcept override {
  std::lock_guard<std::recursive_mutex> lock(gate);
  *o=nullptr;if(mode!=0)return E_FAIL;
  int r=begin_item(state,i); if(r==1)*o=this;return r?S_OK:E_ABORT;
 }
 HR PrepareOperation(Int32 mode) noexcept override{return mode?E_FAIL:check();}
 HR Write(const void* p,UInt32 n,UInt32* done) noexcept override{
  std::lock_guard<std::recursive_mutex> lock(gate);
  if(done)*done=0;if(n&&!push_bytes(state,p,n))return E_ABORT;
  if(done)*done=n;return S_OK;
 }
 HR SetOperationResult(Int32 r) noexcept override{std::lock_guard<std::recursive_mutex> lock(gate);operation=r;return !r&&finish_item(state)?S_OK:E_FAIL;}
};
struct Prop: PROPVARIANT {
 Prop(){PropVariantInit(this);}
 ~Prop(){PropVariantClear(this);}
 UInt64 num(){switch(vt){case VT_EMPTY:return 0;case VT_BOOL:return boolVal!=0;case VT_UI4:return ulVal;case VT_UI8:return uhVal.QuadPart;default:return ~0ULL;}}
};
bool clean(IInArchive* a){
 for(auto id:{kpidErrorFlags,kpidWarningFlags,kpidIsVolume,kpidOffset}){
  Prop v;if(a->GetArchiveProperty(id,&v)!=S_OK||v.num())return false;
 }return true;
}
bool unpack(IInArchive* a,Streams& s,UInt64 len){
 UInt32 n;Prop physical;
 if(a->Open(&s,nullptr,&s)!=S_OK){s.openFailed=true;return false;}
 if(!clean(a)||a->GetNumberOfItems(&n)!=S_OK||!n||n>50000)return false;
 if(a->GetArchiveProperty(kpidPhySize,&physical)!=S_OK||physical.num()!=len)return false;
 for(UInt32 i=0;i<n;i++){
  Prop path,dir,size,attr,posix;
  auto get=[&](PROPID id,Prop& v){return a->GetProperty(i,id,&v)==S_OK;};
  if(!get(kpidPath,path)||path.vt!=VT_BSTR||!path.bstrVal||!get(kpidIsDir,dir)||dir.num()>1||
     !get(kpidSize,size)||(!dir.num()&&size.vt!=VT_UI8&&size.vt!=VT_UI4)||!get(kpidAttrib,attr)||!get(kpidPosixAttrib,posix))return false;
  if(attr.num()&FILE_ATTRIBUTE_REPARSE_POINT)return false;
  for(auto mode:{posix.num(),attr.num()>>16}){
   auto t=mode&0170000;if(t&&t!=0100000&&t!=0040000)return false;
  }
  for(auto id:{kpidSymLink,kpidHardLink,kpidNtReparse,kpidCopyLink,kpidIsAltStream,kpidIsAnti,kpidSplitBefore,kpidSplitAfter,kpidIsDeleted}){
   Prop v;if(!get(id,v)||v.num())return false;
  }
  if(!plan(s.state,path.bstrVal,SysStringLen(path.bstrVal),(int)dir.num(),size.num()))return false;
 }
 return a->Extract(nullptr,(UInt32)-1,0,&s)==S_OK&&clean(a);
}
extern "C" int decode(const wchar_t* dll,HANDLE f,unsigned char format,void* state,const wchar_t* pw,UInt64 len){
 static HMODULE module=LoadLibraryExW(dll,nullptr,LOAD_LIBRARY_SEARCH_SYSTEM32|LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR);
 if(!module)return 4;
 auto create=(HRESULT(WINAPI*)(const GUID*,const GUID*,void**))GetProcAddress(module,"CreateObject");
 GUID cls={0x23170F69,0x40C1,0x278A,{0x10,0,0,1,0x10,format,0,0}};
 IInArchive* a=nullptr;if(!create||create(&cls,&IID_IInArchive,(void**)&a)!=S_OK)return 4;
 Streams s;s.file=f;s.password=pw;s.state=state;
 bool ok=unpack(a,s,len);a->Close();a->Release();
 if(ok)return 0;
 if(!s.requested)return 1;
 using namespace NArchive::NExtract::NOperationResult;
 if(!pw||s.operation==kWrongPassword)return 2;
 // Header encryption and formats without an unambiguous password check.
 if(format!=1&&(s.openFailed||s.operation==kDataError||s.operation==kCRCError))return 2;
 return 1;
}
// Compare the archive held open during extraction with the current directory entry.
extern "C" int same_archive(const wchar_t* path,const BY_HANDLE_FILE_INFORMATION* original){
 if(!original || original->nNumberOfLinks!=1 || !(original->nFileIndexHigh|original->nFileIndexLow))return 0;
 HANDLE h=CreateFileW(path,FILE_READ_ATTRIBUTES,FILE_SHARE_READ|FILE_SHARE_DELETE,nullptr,OPEN_EXISTING,FILE_FLAG_OPEN_REPARSE_POINT,nullptr);
 if(h==INVALID_HANDLE_VALUE)return 0;
 BY_HANDLE_FILE_INFORMATION now={};BOOL ok=GetFileInformationByHandle(h,&now);CloseHandle(h);
 return ok && !(now.dwFileAttributes&(FILE_ATTRIBUTE_REPARSE_POINT|FILE_ATTRIBUTE_DIRECTORY|FILE_ATTRIBUTE_READONLY))
  && now.nNumberOfLinks==1 && now.dwVolumeSerialNumber==original->dwVolumeSerialNumber
  && now.nFileIndexLow==original->nFileIndexLow && now.nFileIndexHigh==original->nFileIndexHigh
  && now.nFileSizeLow==original->nFileSizeLow && now.nFileSizeHigh==original->nFileSizeHigh
  && !CompareFileTime(&now.ftCreationTime,&original->ftCreationTime)
  && !CompareFileTime(&now.ftLastWriteTime,&original->ftLastWriteTime);
}
struct RecycleGuard final : IFileOperationProgressSink {
 const BY_HANDLE_FILE_INFORMATION* original=nullptr;
 bool accepted=false;
 HR QueryInterface(REFIID id,void** p) override{
  *p=nullptr;if(id!=IID_IUnknown&&id!=IID_IFileOperationProgressSink)return E_NOINTERFACE;
  *p=this;return S_OK;
 }
 ULONG STDMETHODCALLTYPE AddRef() override{return 2;}
 ULONG STDMETHODCALLTYPE Release() override{return 1;}
 HR StartOperations() override{return S_OK;}
 HR FinishOperations(HRESULT) override{return S_OK;}
 HR PreDeleteItem(DWORD flags,IShellItem* item) override{
  if(!(flags&TSF_DELETE_RECYCLE_IF_POSSIBLE)||!item)return E_ABORT;
  PWSTR path=nullptr;
  if(FAILED(item->GetDisplayName(SIGDN_FILESYSPATH,&path)))return E_ABORT;
  bool ok=same_archive(path,original)!=0;CoTaskMemFree(path);return ok?S_OK:E_ABORT;
 }
 HR PostDeleteItem(DWORD,IShellItem*,HRESULT hr,IShellItem* recycled) override{
  accepted=SUCCEEDED(hr)&&recycled;return S_OK;
 }
 HR PreRenameItem(DWORD,IShellItem*,LPCWSTR) override{return E_ABORT;}
 HR PostRenameItem(DWORD,IShellItem*,LPCWSTR,HRESULT,IShellItem*) override{return E_ABORT;}
 HR PreMoveItem(DWORD,IShellItem*,IShellItem*,LPCWSTR) override{return E_ABORT;}
 HR PostMoveItem(DWORD,IShellItem*,IShellItem*,LPCWSTR,HRESULT,IShellItem*) override{return E_ABORT;}
 HR PreCopyItem(DWORD,IShellItem*,IShellItem*,LPCWSTR) override{return E_ABORT;}
 HR PostCopyItem(DWORD,IShellItem*,IShellItem*,LPCWSTR,HRESULT,IShellItem*) override{return E_ABORT;}
 HR PreNewItem(DWORD,IShellItem*,LPCWSTR) override{return E_ABORT;}
 HR PostNewItem(DWORD,IShellItem*,LPCWSTR,LPCWSTR,DWORD,HRESULT,IShellItem*) override{return E_ABORT;}
 HR UpdateProgress(UINT,UINT) override{return S_OK;}
 HR ResetTimer() override{return S_OK;}
 HR PauseTimer() override{return S_OK;}
 HR ResumeTimer() override{return S_OK;}
};
// Unattended: ask specifically for a recycle transfer. Never issue DeleteItem
// or approve a fallback prompt. The caller verifies the original file handle.
static int recycle_only(const wchar_t* path,const BY_HANDLE_FILE_INFORMATION* original){
 IShellItem *src=nullptr,*parent=nullptr,*bin=nullptr,*moved=nullptr;
 ITransferSource* transfer=nullptr;
 PWSTR resolved=nullptr;
 bool ok=SHCreateItemFromParsingName(path,nullptr,IID_PPV_ARGS(&src))==S_OK&&
  src->GetParent(&parent)==S_OK&&
  parent->BindToHandler(nullptr,BHID_Transfer,IID_PPV_ARGS(&transfer))==S_OK&&
  SHGetKnownFolderItem(FOLDERID_RecycleBinFolder,KF_FLAG_DEFAULT,nullptr,IID_PPV_ARGS(&bin))==S_OK&&
  src->GetDisplayName(SIGDN_FILESYSPATH,&resolved)==S_OK&&
  same_archive(resolved,original)&&same_archive(path,original);
 HRESULT hr=ok?transfer->RecycleItem(src,bin,TSF_NORMAL,&moved):E_FAIL;
 // A file transfer can finish with DONT_PROCESS_CHILDREN. Do not accept
 // generic successes such as PENDING, USER_IGNORED or USER_RETRY.
 ok=(hr==S_OK||hr==COPYENGINE_S_DONT_PROCESS_CHILDREN)&&moved!=nullptr;
 if(resolved)CoTaskMemFree(resolved);
 if(moved)moved->Release();if(bin)bin->Release();if(transfer)transfer->Release();
 if(parent)parent->Release();if(src)src->Release();
 return ok;
}
extern "C" int recycle_local(const wchar_t* path,const BY_HANDLE_FILE_INFORMATION* original,int quiet){
 if(!same_archive(path,original))return 0;
 if(quiet)return recycle_only(path,original);
 IFileOperation* op=nullptr;IShellItem* item=nullptr;RecycleGuard guard;guard.original=original;BOOL aborted=TRUE;
 if(FAILED(CoCreateInstance(CLSID_FileOperation,nullptr,CLSCTX_INPROC_SERVER,IID_PPV_ARGS(&op))))return 0;
 bool ok=SUCCEEDED(SHCreateItemFromParsingName(path,nullptr,IID_PPV_ARGS(&item)))&&
 SUCCEEDED(op->SetOperationFlags(FOFX_RECYCLEONDELETE|FOF_ALLOWUNDO|FOF_NOERRORUI|FOF_SILENT|FOFX_EARLYFAILURE))&&
 SUCCEEDED(op->DeleteItem(item,&guard))&&SUCCEEDED(op->PerformOperations())&&
 SUCCEEDED(op->GetAnyOperationsAborted(&aborted))&&!aborted&&guard.accepted;
 if(item)item->Release();op->Release();return ok;
}