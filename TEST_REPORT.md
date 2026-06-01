# 测试报告

日期：2026-06-01

## 测试范围

项目路径：

```text
d:\AI\solana_token\anchor
```

本次测试覆盖：

- Rust 单元测试
- Anchor/SBF 合约构建
- Anchor 指令级集成测试（`solana-program-test` + 真实 SBF `.so`）
- Program id 与源码、配置、部署 keypair 的一致性检查
- Devnet 部署前后的权限与风险检查

## 当前合约信息

- Program id：`ETUMkrsgrm3CmkH6FftWdHuokQLpDanbdCLzvh92LkKp`
- 合约二进制文件：`target/deploy/token_release.so`
- Program keypair：`target/deploy/token_release-keypair.json`
- 已确认股东/创始人接收钱包：`GGHdy99YmAAmK8nKhofG4PhfkckyCvBfC4jeEcJcyhyG`
- 已确认技术团队钱包：`Cfg9wCbnSoX2AwKLWGytG84vm4SJ3ziimbygYhw1eopW`
- 已确认运营团队钱包：`JAjVr2XMDsRz28Hiz6bNtfsqGwH7BU6RQK8AwgzN1KnQ`

当前代币模型：

- 创始人/股东额度：`300,000,000`，进入合约 PDA Vault 锁仓
- 创始人/股东释放方式：30 期，每期 `10,000,000`
- 技术团队额度：`100,000,000`，放入技术团队 ATA，并在 SPL Token 层永久冻结
- 运营团队额度：`50,000,000`，不由本合约锁仓

## 已确认上线地址

| 参数 | 当前值 | 说明 |
| --- | --- | --- |
| Program id | `ETUMkrsgrm3CmkH6FftWdHuokQLpDanbdCLzvh92LkKp` | 当前合约地址 |
| 股东/创始人钱包 | `GGHdy99YmAAmK8nKhofG4PhfkckyCvBfC4jeEcJcyhyG` | 接收每期释放的股东代币 |
| 技术团队钱包 | `Cfg9wCbnSoX2AwKLWGytG84vm4SJ3ziimbygYhw1eopW` | 持有技术团队 100,000,000 代币，其 ATA 应被冻结 |
| 运营团队钱包 | `JAjVr2XMDsRz28Hiz6bNtfsqGwH7BU6RQK8AwgzN1KnQ` | 接收运营团队 50,000,000 代币，不由本合约锁仓 |

股东/创始人钱包用途：

```text
claim_founder 成功后，每期 10,000,000 代币会从合约 PDA Vault 转入该钱包对应的 token account。
```

注意：

```text
该地址只负责接收释放代币，不等同于 authority、upgrade authority、freeze authority 或 mint authority。
```

技术团队钱包用途：

```text
技术团队 100,000,000 代币应转入该钱包对应的 ATA。
该 ATA 需要通过 SPL Token freeze authority 冻结，冻结后不能交易或转出。
```

运营团队钱包用途：

```text
运营团队 50,000,000 代币应转入该钱包对应的 ATA。
该部分代币不进入本合约 PDA Vault，也不受本合约释放条件限制。
```

## 完整测试命令

```bash
bash scripts/test.sh
```

结果：

```text
running 8 tests
test result: ok. 8 passed; 0 failed

running 2 tests
test result: ok. 2 passed; 0 failed
```

说明：`scripts/test.sh` 会先执行 `scripts/build.sh`，再运行 `cargo test --quiet`。这样指令级集成测试在干净环境中也能找到真实 SBF 文件 `target/deploy/token_release.so`。

## 合约构建

```bash
bash scripts/build.sh
```

结果：

```text
Finished release [optimized]
```

构建脚本实际使用：

```bash
anchor build --no-idl -- -- --locked
```

## Anchor 指令级集成测试

测试文件：

```text
programs/token_release/tests/instruction_flow.rs
```

集成测试使用 `solana-program-test` 加载真实 SBF 合约，并直接构造 Anchor 指令数据和账户列表。覆盖内容包括：

- `initialize`：初始化配置账户、Vault Authority PDA、Vault Token Account
- `deposit_founder_allocation`：把 `300,000,000` 创始人/股东额度从 authority token account 转入合约 Vault
- `report_market_cap`：连续 8 次市值观察，每次按链上 `Clock` 推进 24 小时以上
- `start_release`：满足 7 天持有期和观察次数后创建第 1 期释放计划
- `claim_founder`：创始人领取第 1 期 `10,000,000`
- 权限保护：非 authority 不能上报市值
- 市值门槛保护：低于目标市值会被拒绝
- 未成熟释放保护：观察不足时不能开启释放
- 重复领取保护：已领取后的二次领取会被拒绝

当前指令级集成测试结果：

```text
running 2 tests
test full_founder_release_instruction_flow ... ok
test instruction_guards_reject_invalid_flows ... ok
```

## 单元测试覆盖

当前 8 条单元测试覆盖：

- 市值目标公式：`6000 * 2^n`
- 非法释放期数校验：第 `0` 期和第 `31` 期会被拒绝
- 按 mint decimals 计算 token 数量
- 过大 decimals 导致的溢出保护
- 合约 Vault 只包含创始人/股东 `300,000,000`
- 30 期释放总和正好等于 `300,000,000`
- 技术团队 `100,000,000` 不进入合约 Vault
- 技术团队额度作为外部冻结分配处理

## 上线权限说明

主网上线前必须明确以下 4 类权限，它们不是同一种权限，不能混用。

### 1. authority 管理钱包/多签地址

`authority` 是本 Anchor 合约的业务管理员。

在当前合约中，`authority` 可以执行：

```text
initialize
deposit_founder_allocation
report_market_cap
start_release
```

风险：

- 如果 authority 是单个个人钱包，私钥泄露后可能被恶意上报市值或开启释放。
- 如果 authority 丢失，后续市值上报和释放流程可能被卡死。

建议：

```text
主网使用多签钱包作为 authority。
不要使用个人热钱包作为长期 authority。
```

### 2. upgrade authority 地址

`upgrade authority` 是 Solana 可升级合约的代码升级权限。

它可以：

```text
升级合约
替换合约代码
修复 bug
也可能被滥用为恶意升级
```

风险：

- 这是最高危权限之一。
- 如果被盗，可以直接替换链上合约逻辑。
- 如果销毁，以后合约无法再升级，发现 bug 也不能修。

建议：

```text
测试期可以由部署钱包持有。
主网上线前建议转给技术/治理多签。
稳定后是否销毁，需要在“可升级修复能力”和“不可篡改信任”之间做最终选择。
```

### 3. freeze authority 地址

`freeze authority` 是 SPL Token mint 的冻结权限。

它可以：

```text
冻结某个 token account
解冻某个 token account
```

被冻结的 token account：

```text
不能转账
不能卖出
不能正常交易流转
```

本项目用途：

```text
技术团队 100,000,000 代币放入技术团队 ATA 后，通过 freeze authority 永久冻结。
```

风险：

- 如果 freeze authority 被滥用，可能冻结其他用户账户。
- 如果冻结技术团队 ATA 后立刻撤销 freeze authority，该账户将永远无法解冻。
- 如果提前撤销 freeze authority，将无法再冻结技术团队 ATA。

建议：

```text
先冻结技术团队 ATA。
确认技术团队 ATA 余额为 100,000,000 且状态为 Frozen。
之后再决定 freeze authority 是转多签/治理账户，还是彻底撤销。
```

### 4. mint authority 是否撤销

`mint authority` 是 SPL Token 的增发权限。

它可以：

```text
继续 mint 新代币
增加总供应量
改变市场和分配模型
```

风险：

- 如果 mint authority 保留，市场会认为项目方仍可增发。
- 如果私钥泄露，攻击者可以恶意增发。
- 如果撤销后发现少发或发错，将无法补发。

建议：

```text
确认全部代币分配无误后，主网应撤销 mint authority。
如果项目承诺固定总量，mint authority 必须撤销。
```

## 推荐主网权限配置

```text
authority：多签钱包
upgrade authority：技术/治理多签
freeze authority：冻结技术团队 ATA 后转多签/治理账户，或确认无后续需求后撤销
mint authority：全部代币发行完成并核对无误后撤销
```

四类权限的核心区别：

```text
authority：控制合约业务流程
upgrade authority：控制合约代码是否能被替换
freeze authority：控制 SPL Token 账户是否能被冻结/解冻
mint authority：控制是否还能继续增发代币
```

## 构建说明

当前环境：

- Solana CLI：`1.18.17`
- Anchor CLI：`0.30.1`

为了兼容 Solana 1.18 的 SBF 构建工具链，`Cargo.lock` 保持 lockfile version `3`。

构建脚本设置了：

```bash
RUSTFLAGS="--cfg procmacro2_semver_exempt"
```

这是当前 Anchor/Solana 工具链组合下需要的兼容参数。

## 已知限制

- 当前 `scripts/build.sh` 使用 `--no-idl`，暂时跳过 IDL 生成。
- IDL 生成在当前 Anchor `0.30.1` 工具链环境下仍需后续单独修复。
- 技术团队永久冻结属于 SPL Token 操作流程，不在本 Anchor 合约内部执行，需要在发币流程中单独验证。
- Devnet 真实链上的完整释放流程至少需要跨 7 天观察期，不能像本地测试一样直接修改 `Clock` sysvar。

## 测试结论

当前项目已完成指令级集成测试补齐，并通过完整测试：

- 单元测试：8/8 通过
- Anchor 指令级集成测试：2/2 通过
- SBF 构建：通过

结论：合约核心释放流程和关键防护条件已被自动化测试覆盖。创始人/股东 `300,000,000` PDA Vault 锁仓、满足市值观察后开启释放、创始人领取第 1 期 `10,000,000` 的链上指令流已验证通过。
