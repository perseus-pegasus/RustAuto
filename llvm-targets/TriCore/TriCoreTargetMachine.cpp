//===-- TriCoreTargetMachine.cpp - TriCore TargetMachine ------------------===//
//
// Part of the RustAuto Project.
//
//===----------------------------------------------------------------------===//

#include "TriCoreTargetMachine.h"
#include "TargetInfo/TriCoreTargetInfo.h"
#include "TriCore.h"
#include "TriCoreMachineFunctionInfo.h"
#include "TriCoreTargetObjectFile.h"
#include "TriCoreTargetTransformInfo.h"
#include "llvm/Analysis/DomTreeUpdater.h"
#include "llvm/Analysis/TargetTransformInfo.h"
#include "llvm/CodeGen/Passes.h"
#include "llvm/CodeGen/TargetLoweringObjectFileImpl.h"
#include "llvm/CodeGen/TargetPassConfig.h"
#include "llvm/IR/Dominators.h"
#include "llvm/IR/Instructions.h"
#include "llvm/InitializePasses.h"
#include "llvm/MC/TargetRegistry.h"
#include "llvm/Pass.h"
#include "llvm/Support/Compiler.h"
#include "llvm/Transforms/Utils/Local.h"
#include "llvm/Transforms/Utils/SimplifyCFGOptions.h"
#include <optional>

using namespace llvm;

namespace {
class TriCoreCodeSizePhiFoldPass : public FunctionPass {
public:
  static char ID;
  TriCoreCodeSizePhiFoldPass() : FunctionPass(ID) {}

  void getAnalysisUsage(AnalysisUsage &AU) const override {
    AU.addRequired<DominatorTreeWrapperPass>();
    AU.addRequired<TargetTransformInfoWrapperPass>();
  }

  bool runOnFunction(Function &F) override {
    if (skipFunction(F) || !F.hasOptSize())
      return false;

    DominatorTree &DT = getAnalysis<DominatorTreeWrapperPass>().getDomTree();
    const TargetTransformInfo &TTI =
        getAnalysis<TargetTransformInfoWrapperPass>().getTTI(F);

    bool Folded = false;
    for (BasicBlock &BB : F) {
      auto *PN = dyn_cast<PHINode>(BB.begin());
      if (!PN || PN->getNumIncomingValues() != 2)
        continue;
      if (isa<PHINode>(std::next(PN->getIterator())))
        continue;

      BasicBlock *BB0 = PN->getIncomingBlock(0);
      BasicBlock *BB1 = PN->getIncomingBlock(1);
      if (BB0 == BB1 || BB0 == &BB || BB1 == &BB)
        continue;

      auto *B0 = dyn_cast<BinaryOperator>(PN->getIncomingValue(0));
      auto *B1 = dyn_cast<BinaryOperator>(PN->getIncomingValue(1));
      if (!B0 || !B1 || B0 == B1 || !B0->hasOneUse() || !B1->hasOneUse())
        continue;
      if (B0->getOpcode() != B1->getOpcode() || !B0->isCommutative())
        continue;
      if (B0->getParent() != BB0 || B1->getParent() != BB1)
        continue;

      Value *Common = nullptr;
      Value *Other0 = nullptr;
      Value *Other1 = nullptr;
      for (unsigned i = 0; i < 2 && !Common; ++i) {
        for (unsigned j = 0; j < 2 && !Common; ++j) {
          if (B0->getOperand(i) == B1->getOperand(j)) {
            Common = B0->getOperand(i);
            Other0 = B0->getOperand(1 - i);
            Other1 = B1->getOperand(1 - j);
          }
        }
      }
      if (!Common || Other0 == B0 || Other1 == B1 || Common == B0 ||
          Common == B1)
        continue;

      bool DomOk = isa<Argument>(Common) || isa<Constant>(Common);
      if (!DomOk) {
        if (auto *CI = dyn_cast<Instruction>(Common)) {
          DomOk = CI->getParent() != BB0 && CI->getParent() != BB1 &&
                  DT.dominates(CI, &BB);
        }
      }
      if (!DomOk)
        continue;

      auto *NewPhi = PHINode::Create(PN->getType(), 2, PN->getName() + ".cmn",
                                     PN->getIterator());
      NewPhi->addIncoming(Other0, BB0);
      NewPhi->addIncoming(Other1, BB1);

      // Keep NewPhi on LHS and Common on RHS for two-address register tying.
      auto *NewBin = BinaryOperator::Create(B0->getOpcode(), NewPhi, Common, "",
                                            BB.getFirstInsertionPt());
      NewBin->copyIRFlags(B0);
      NewBin->andIRFlags(B1);
      NewBin->setDebugLoc(
          DebugLoc::getMergedLocation(B0->getDebugLoc(), B1->getDebugLoc()));

      PN->replaceAllUsesWith(NewBin);
      PN->eraseFromParent();
      B0->eraseFromParent();
      B1->eraseFromParent();
      Folded = true;
    }

    if (!Folded)
      return false;

    DomTreeUpdater DTU(DT, DomTreeUpdater::UpdateStrategy::Eager);
    SimplifyCFGOptions Opts;
    Opts.sinkCommonInsts(true).hoistCommonInsts(true);
    for (unsigned Iter = 0; Iter < 16; ++Iter) {
      bool IterChanged = false;
      for (auto BI = F.begin(), BE = F.end(); BI != BE;) {
        BasicBlock *Cur = &*BI++;
        if (DTU.isBBPendingDeletion(Cur))
          continue;
        if (simplifyCFG(Cur, TTI, &DTU, Opts)) {
          DTU.flush();
          IterChanged = true;
          break;
        }
      }
      if (!IterChanged)
        break;
    }
    return true;
  }
};

char TriCoreCodeSizePhiFoldPass::ID = 0;

class TriCorePassConfig : public TargetPassConfig {
public:
  TriCorePassConfig(TriCoreTargetMachine &TM, PassManagerBase &PM)
      : TargetPassConfig(TM, PM) {
    if (TM.getOptLevel() != CodeGenOptLevel::None)
      substitutePass(&PostRASchedulerID, &PostMachineSchedulerID);
  }

  TriCoreTargetMachine &getTriCoreTargetMachine() const {
    return getTM<TriCoreTargetMachine>();
  }

  void addIRPasses() override {
    if (getOptLevel() != CodeGenOptLevel::None)
      addPass(createTriCoreCodeSizePhiFoldPass());
    addPass(createAtomicExpandLegacyPass());
    TargetPassConfig::addIRPasses();
  }

  bool addInstSelector() override {
    addPass(createTriCoreISelDag(getTriCoreTargetMachine(), getOptLevel()));
    return false;
  }

  void addPreEmitPass() override {
    addPass(createTriCoreLoopOptPass());
    addPass(&BranchRelaxationPassID);
    addPass(createTriCoreCompressInstPass());
  }
};
} // end anonymous namespace

INITIALIZE_PASS_BEGIN(TriCoreCodeSizePhiFoldPass, "tricore-oz-phi-fold",
                      "TriCore Oz Commutative PHI BinOp Folding", false, false)
INITIALIZE_PASS_DEPENDENCY(DominatorTreeWrapperPass)
INITIALIZE_PASS_DEPENDENCY(TargetTransformInfoWrapperPass)
INITIALIZE_PASS_END(TriCoreCodeSizePhiFoldPass, "tricore-oz-phi-fold",
                    "TriCore Oz Commutative PHI BinOp Folding", false, false)

FunctionPass *llvm::createTriCoreCodeSizePhiFoldPass() {
  return new TriCoreCodeSizePhiFoldPass();
}

TriCoreTargetMachine::TriCoreTargetMachine(
    const Target &T, const Triple &TT, StringRef CPU, StringRef FS,
    const TargetOptions &Options, std::optional<Reloc::Model> RM,
    std::optional<CodeModel::Model> CM, CodeGenOptLevel OL, bool JIT)
    : CodeGenTargetMachineImpl(
          T, TT.computeDataLayout(), TT, CPU, FS, Options,
          RM.value_or(Reloc::Static),
          getEffectiveCodeModel(CM, CodeModel::Small), OL),
      TLOF(std::make_unique<TriCoreTargetObjectFile>()),
      Subtarget(TT, std::string(CPU), std::string(FS), *this) {
  initAsmInfo();
}

TriCoreTargetMachine::~TriCoreTargetMachine() = default;

TargetPassConfig *TriCoreTargetMachine::createPassConfig(PassManagerBase &PM) {
  return new TriCorePassConfig(*this, PM);
}

TargetTransformInfo
TriCoreTargetMachine::getTargetTransformInfo(const Function &F) const {
  return TargetTransformInfo(std::make_unique<TriCoreTTIImpl>(this, F));
}

MachineFunctionInfo *TriCoreTargetMachine::createMachineFunctionInfo(
    BumpPtrAllocator &Allocator, const Function &F,
    const TargetSubtargetInfo *STI) const {
  return TriCoreMachineFunctionInfo::create<TriCoreMachineFunctionInfo>(
      Allocator, F, STI);
}

extern "C" LLVM_ABI LLVM_EXTERNAL_VISIBILITY void
LLVMInitializeTriCoreTarget() {
  RegisterTargetMachine<TriCoreTargetMachine> X(getTheTriCoreTarget());
  PassRegistry &PR = *PassRegistry::getPassRegistry();
  initializeTriCoreAsmPrinterPass(PR);
  initializeTriCoreDAGToDAGISelLegacyPass(PR);
  initializeTriCoreCompressInstPassPass(PR);
  initializeTriCoreLoopOptPassPass(PR);
  initializeTriCoreCodeSizePhiFoldPassPass(PR);
}
