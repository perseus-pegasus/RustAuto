//===-- RH850TargetMachine.cpp - RH850 TargetMachine ----------------------===//
//
// Part of the RustAuto Project.
//
//===----------------------------------------------------------------------===//

#include "RH850TargetMachine.h"
#include "RH850.h"
#include "RH850MachineFunctionInfo.h"
#include "RH850TargetObjectFile.h"
#include "RH850TargetTransformInfo.h"
#include "TargetInfo/RH850TargetInfo.h"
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
class RH850CodeSizePhiFoldPass : public FunctionPass {
public:
  static char ID;
  RH850CodeSizePhiFoldPass() : FunctionPass(ID) {}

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
    // Keep RH850 16-bit bne/br (4 B smaller than two 32-bit cmov ops).
    Opts.sinkCommonInsts(true).hoistCommonInsts(true).speculateBlocks(false);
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

char RH850CodeSizePhiFoldPass::ID = 0;

class RH850PassConfig : public TargetPassConfig {
public:
  RH850PassConfig(RH850TargetMachine &TM, PassManagerBase &PM)
      : TargetPassConfig(TM, PM) {
    if (TM.getOptLevel() != CodeGenOptLevel::None)
      substitutePass(&PostRASchedulerID, &PostMachineSchedulerID);
  }

  RH850TargetMachine &getRH850TargetMachine() const {
    return getTM<RH850TargetMachine>();
  }

  void addIRPasses() override {
    if (getOptLevel() != CodeGenOptLevel::None)
      addPass(createRH850CodeSizePhiFoldPass());
    addPass(createAtomicExpandLegacyPass());
    TargetPassConfig::addIRPasses();
  }

  bool addInstSelector() override {
    addPass(createRH850ISelDag(getRH850TargetMachine(), getOptLevel()));
    return false;
  }

  void addPreEmitPass() override {
    addPass(&BranchRelaxationPassID);
    addPass(createRH850CompressInstPass());
  }
};
} // end anonymous namespace

INITIALIZE_PASS_BEGIN(RH850CodeSizePhiFoldPass, "rh850-oz-phi-fold",
                      "RH850 Oz Commutative PHI BinOp Folding", false, false)
INITIALIZE_PASS_DEPENDENCY(DominatorTreeWrapperPass)
INITIALIZE_PASS_DEPENDENCY(TargetTransformInfoWrapperPass)
INITIALIZE_PASS_END(RH850CodeSizePhiFoldPass, "rh850-oz-phi-fold",
                    "RH850 Oz Commutative PHI BinOp Folding", false, false)

FunctionPass *llvm::createRH850CodeSizePhiFoldPass() {
  return new RH850CodeSizePhiFoldPass();
}

RH850TargetMachine::RH850TargetMachine(
    const Target &T, const Triple &TT, StringRef CPU, StringRef FS,
    const TargetOptions &Options, std::optional<Reloc::Model> RM,
    std::optional<CodeModel::Model> CM, CodeGenOptLevel OL, bool JIT)
    : CodeGenTargetMachineImpl(
          T, TT.computeDataLayout(Options.MCOptions.getABIName()), TT, CPU, FS,
          Options, RM.value_or(Reloc::Static),
          getEffectiveCodeModel(CM, CodeModel::Small), OL),
      TLOF(std::make_unique<RH850TargetObjectFile>()),
      Subtarget(TT, std::string(CPU), std::string(FS), *this) {
  initAsmInfo();
}

RH850TargetMachine::~RH850TargetMachine() = default;

TargetPassConfig *RH850TargetMachine::createPassConfig(PassManagerBase &PM) {
  return new RH850PassConfig(*this, PM);
}

TargetTransformInfo
RH850TargetMachine::getTargetTransformInfo(const Function &F) const {
  return TargetTransformInfo(std::make_unique<RH850TTIImpl>(this, F));
}

MachineFunctionInfo *RH850TargetMachine::createMachineFunctionInfo(
    BumpPtrAllocator &Allocator, const Function &F,
    const TargetSubtargetInfo *STI) const {
  return RH850MachineFunctionInfo::create<RH850MachineFunctionInfo>(
      Allocator, F, STI);
}

extern "C" LLVM_ABI LLVM_EXTERNAL_VISIBILITY void
LLVMInitializeRH850Target() {
  RegisterTargetMachine<RH850TargetMachine> X(getTheRH850Target());
  PassRegistry &PR = *PassRegistry::getPassRegistry();
  initializeRH850AsmPrinterPass(PR);
  initializeRH850DAGToDAGISelLegacyPass(PR);
  initializeRH850CompressInstPassPass(PR);
  initializeRH850CodeSizePhiFoldPassPass(PR);
}
