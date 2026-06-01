# Devnet 测试报告

日期：2026-06-01

## 测试结论

本次 Devnet 测试完成了以下事项：

- Devnet 钱包导入与地址校验
- Devnet 测试 SOL 余额确认
- SBF 合约重新构建
- 合约部署到 Solana Devnet
- Devnet 链上 program 信息查询验证
- 部署后余额复核
- 上线权限项初步分析

结论：合约已成功部署到 Devnet，Program id 与项目配置一致。当前可以进入 Devnet 后续业务流程演练阶段，但还不建议直接主网上线。

## 钱包与网络

- Devnet 钱包地址：`9PRXFkKqqBToZbM9x7i3uhtvcC5LaXN68FAE7ku1i1m4`
- WSL keypair 路径：`/root/.config/solana/id.json`
- Devnet RPC：`https://api.devnet.solana.com`
- 已确认股东/创始人接收钱包：`GGHdy99YmAAmK8nKhofG4PhfkckyCvBfC4jeEcJcyhyG`
- 已确认技术团队钱包：`Cfg9wCbnSoX2AwKLWGytG84vm4SJ3ziimbygYhw1eopW`
- 已确认运营团队钱包：`JAjVr2XMDsRz28Hiz6bNtfsqGwH7BU6RQK8AwgzN1KnQ`

导入后校验地址：

```text
address=9PRXFkKqqBToZbM9x7i3uhtvcC5LaXN68FAE7ku1i1m4
```

部署前余额：

```text
9.990969574 SOL
```

部署后余额：

```text
5.379348574 SOL
```

本次部署约消耗：

```text
4.611621 SOL
```

主要消耗来自可升级程序部署和 ProgramData 账户租金。

## 已确认上线地址

| 参数 | 当前值 | 说明 |
| --- | --- | --- |
| Program id | `ETUMkrsgrm3CmkH6FftWdHuokQLpDanbdCLzvh92LkKp` | 当前 Devnet 已部署合约地址 |
| 部署/升级钱包 | `9PRXFkKqqBToZbM9x7i3uhtvcC5LaXN68FAE7ku1i1m4` | 当前 Devnet upgrade authority |
| 股东/创始人钱包 | `GGHdy99YmAAmK8nKhofG4PhfkckyCvBfC4jeEcJcyhyG` | 接收每期释放的股东代币 |
| 技术团队钱包 | `Cfg9wCbnSoX2AwKLWGytG84vm4SJ3ziimbygYhw1eopW` | 持有技术团队 100,000,000 代币，其 ATA 应被冻结 |
| 运营团队钱包 | `JAjVr2XMDsRz28Hiz6bNtfsqGwH7BU6RQK8AwgzN1KnQ` | 接收运营团队 50,000,000 代币，不由本合约锁仓 |

股东/创始人钱包用途：

```text
合约初始化时作为 founder_wallet 写入 ReleaseConfig。
后续 claim_founder 成功后，每期 10,000,000 代币会转入该钱包对应的 token account。
```

注意：

```text
股东/创始人钱包不等同于 authority。
authority 负责上报市值和开启释放；股东/创始人钱包只负责签名领取并接收释放代币。
```

技术团队钱包用途：

```text
合约初始化时作为 tech_team_wallet 写入 ReleaseConfig，作为元数据记录。
技术团队 100,000,000 代币不进入合约 PDA Vault，应在 SPL Token 层转入该钱包 ATA 并冻结。
```

运营团队钱包用途：

```text
运营团队 50,000,000 代币不进入本合约 PDA Vault。
该钱包只在发币分配流程中接收运营团队代币，不受本合约释放条件限制。
```

## 构建结果

执行命令：

```bash
bash scripts/build.sh
```

结果：

```text
Finished release [optimized]
```

部署使用的合约文件：

```text
target/deploy/token_release.so
```

部署使用的 program keypair：

```text
target/deploy/token_release-keypair.json
```

该 keypair 对应 program id：

```text
ETUMkrsgrm3CmkH6FftWdHuokQLpDanbdCLzvh92LkKp
```

## Devnet 部署结果

由于 WSL 环境访问官方 Devnet RPC 存在超时，本次实际部署使用 Windows 侧 Solana CLI，并开启 `--use-rpc`。

部署命令：

```powershell
solana.exe program deploy `
  --use-rpc `
  --url https://api.devnet.solana.com `
  --program-id target\deploy\token_release-keypair.json `
  --keypair \\wsl$\Ubuntu\root\.config\solana\id.json `
  --fee-payer \\wsl$\Ubuntu\root\.config\solana\id.json `
  --upgrade-authority \\wsl$\Ubuntu\root\.config\solana\id.json `
  target\deploy\token_release.so
```

部署结果：

```text
Program Id: ETUMkrsgrm3CmkH6FftWdHuokQLpDanbdCLzvh92LkKp
```

## 链上 Program 验证

查询命令：

```powershell
solana.exe program show `
  --url https://api.devnet.solana.com `
  --keypair \\wsl$\Ubuntu\root\.config\solana\id.json `
  ETUMkrsgrm3CmkH6FftWdHuokQLpDanbdCLzvh92LkKp
```

查询结果：

```text
Program Id: ETUMkrsgrm3CmkH6FftWdHuokQLpDanbdCLzvh92LkKp
Owner: BPFLoaderUpgradeab1e11111111111111111111111
ProgramData Address: Ar8bMvDdfMBtiNcRH1LceLDCDFXytbQcDTY1T16Xq29U
Authority: 9PRXFkKqqBToZbM9x7i3uhtvcC5LaXN68FAE7ku1i1m4
Last Deployed In Slot: 466274966
Data Length: 330920 (0x50ca8) bytes
Balance: 2.30440728 SOL
```

验证结论：

- Program id 正确。
- 合约已部署为可升级程序。
- Upgrade authority 当前仍为导入钱包：`9PRXFkKqqBToZbM9x7i3uhtvcC5LaXN68FAE7ku1i1m4`。
- ProgramData 地址已生成，链上程序账户可查询。

## 权限项说明

以下 4 类权限是主网上线前必须单独确认的核心配置项。

### 1. authority 管理钱包/多签地址

`authority` 是本 Anchor 合约的业务管理员。

它可以执行：

```text
初始化合约
存入 3 亿股东锁仓额度
上报市值
开启释放
```

风险：

- 单钱包被盗后，可能被恶意上报市值或错误开启释放。
- 单钱包丢失后，释放流程可能无法继续。

建议：

```text
主网使用多签钱包作为 authority。
```

### 2. upgrade authority 地址

`upgrade authority` 控制 Solana 可升级合约的代码升级。

它可以：

```text
替换链上合约代码
修复 bug
修改释放规则
修改权限逻辑
```

风险：

- 如果被盗，攻击者可以升级为恶意合约。
- 如果销毁，合约不可再升级，bug 也无法修复。

当前 Devnet 状态：

```text
upgrade authority = 9PRXFkKqqBToZbM9x7i3uhtvcC5LaXN68FAE7ku1i1m4
```

主网建议：

```text
上线前转给技术/治理多签。
稳定后是否销毁，需要单独决策。
```

### 3. freeze authority 地址

`freeze authority` 是 SPL Token mint 的冻结权限。

它可以：

```text
冻结 token account
解冻 token account
```

本项目用途：

```text
技术团队 100,000,000 代币放入技术团队 ATA 后永久冻结。
```

风险：

- 如果保留在个人钱包，可能被滥用冻结其他账户。
- 如果冻结后撤销 freeze authority，技术团队 ATA 将永久无法解冻。
- 如果提前撤销 freeze authority，将无法冻结技术团队 ATA。

建议流程：

```text
1. 创建技术团队 ATA
2. 转入 100,000,000 技术团队代币
3. 冻结技术团队 ATA
4. 验证 ATA 状态为 Frozen
5. 再决定 freeze authority 转多签/治理账户或撤销
```

### 4. mint authority 是否撤销

`mint authority` 是 SPL Token 的增发权限。

它可以：

```text
继续增发代币
改变总供应量
稀释现有持有人
```

风险：

- 如果保留，市场会认为项目方仍然可以增发。
- 如果被盗，攻击者可以恶意增发。
- 如果撤销后发现分配错误，将无法补发。

建议：

```text
确认全部代币发行和分配无误后，主网应撤销 mint authority。
```

## 推荐主网权限配置

```text
authority：多签钱包
upgrade authority：技术/治理多签
freeze authority：冻结技术团队 ATA 后转多签/治理账户，或确认无后续需求后撤销
mint authority：全部代币发行完成并核对无误后撤销
```

四类权限的区别：

```text
authority：控制合约业务流程
upgrade authority：控制合约代码是否能被替换
freeze authority：控制 SPL Token 账户是否能被冻结/解冻
mint authority：控制是否还能继续增发代币
```

## 本地自动化测试复核

部署后重新执行了合约单元测试：

```bash
cargo test -p token_release --lib --quiet
```

结果：

```text
running 8 tests
........
test result: ok. 8 passed; 0 failed
```

部署后重新执行 SBF 构建：

```bash
bash scripts/build.sh
```

结果：

```text
Finished release [optimized]
```

`Cargo.lock` 已确认保持：

```text
version = 3
```

这是 Solana 1.18 SBF 构建工具链所需的兼容格式。

## 未完成项与限制

本次 Devnet 测试尚未完成合约业务指令的 Devnet 端到端调用，原因是：

- WSL 环境访问 `https://api.devnet.solana.com` 时多次出现 RPC timeout。
- Windows 侧 Solana CLI 可完成部署和查询，但项目当前没有可直接用于 Devnet 调用合约业务指令的 TypeScript/IDL 客户端。
- 当前项目构建仍使用 `anchor build --no-idl`，IDL 生成流程尚未修复。

已在本地 `solana-program-test` 中覆盖的业务指令流包括：

- `initialize`
- `deposit_founder_allocation`
- `report_market_cap`
- `start_release`
- `claim_founder`

但 Devnet 真实链上的完整释放流程还需要额外演练。特别是：

- `report_market_cap` 需要至少 8 次观察。
- 每次观察必须间隔至少 20 小时。
- 第一期开启释放前需要满足 7 天持有期。
- Devnet 真实链不能像本地测试一样直接修改 `Clock` sysvar。

因此完整释放流程至少需要跨 7 天执行。

## 主网上线前必须补齐

1. 修复或替代 IDL 生成流程。
2. 编写 Devnet 业务指令客户端或脚本，用于调用 `initialize`、`deposit_founder_allocation`、`report_market_cap`、`start_release`、`claim_founder`。
3. 在 Devnet 上完成真实 7 天观察周期演练。
4. 单独演练技术团队 `100,000,000` 代币的 SPL Token 永久冻结流程。
5. 主网上线前确定并执行权限策略：
   - `authority` 使用哪个多签地址。
   - `upgrade authority` 是否转多签或销毁。
   - `freeze authority` 是否转多签、治理账户或销毁。
   - `mint authority` 是否在全部发行完成后撤销。
6. 主网上线前建议做第三方审计或至少独立人工审查。

## 当前上线判断

```text
Devnet 部署：已完成
Devnet program 查询验证：已通过
本地自动化测试：已通过
Devnet 业务端到端释放演练：未完成
Mainnet 上线：暂不建议
```

当前项目可以继续进行 Devnet 业务流程演练，但不建议直接进入 Mainnet。
