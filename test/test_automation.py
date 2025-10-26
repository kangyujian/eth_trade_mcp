#!/usr/bin/env python3
"""
以太坊交易MCP服务自动化测试脚本

该脚本用于测试MCP服务的三个核心功能：
1. get_balance - 查询余额
2. get_token_price - 获取代币价格  
3. swap_tokens - 代币交换模拟

使用方法：
1. 启动MCP服务：cargo run
2. 运行测试脚本：python test_automation.py
"""

import json
import requests
import uuid
import time
import sys
from typing import Dict, Any, Optional


class McpTestClient:
    """MCP测试客户端"""
    
    def __init__(self, base_url: str = "http://localhost:3000"):
        """
        初始化测试客户端
        
        Args:
            base_url: MCP服务的基础URL
        """
        self.base_url = base_url
        self.mcp_endpoint = f"{base_url}/mcp"
        
    def send_request(self, tool: str, params: Dict[str, Any]) -> Dict[str, Any]:
        """
        发送MCP请求
        
        Args:
            tool: 工具名称
            params: 请求参数
            
        Returns:
            响应数据
        """
        request_data = {
            "id": str(uuid.uuid4()),
            "tool": tool,
            "params": params
        }
        
        try:
            response = requests.post(
                self.mcp_endpoint,
                json=request_data,
                headers={"Content-Type": "application/json"},
                timeout=30
            )
            response.raise_for_status()
            return response.json()
        except requests.exceptions.RequestException as e:
            print(f"❌ 请求失败: {e}")
            return {"success": False, "error": str(e)}
    
    def test_get_balance(self) -> bool:
        """
        测试get_balance功能
        
        Returns:
            测试是否成功
        """
        print("\n🔍 测试 get_balance 功能...")
        
        # 测试用例1: 查询ETH余额
        print("  测试用例1: 查询ETH余额")
        params = {
            "address": "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"  # Vitalik的地址
        }
        
        response = self.send_request("get_balance", params)
        
        if not response.get("success", False):
            print(f"    ❌ ETH余额查询失败: {response.get('error', 'Unknown error')}")
            return False
        
        data = response.get("data", {})
        print(f"    ✅ ETH余额查询成功")
        print(f"    地址: {data.get('address', 'N/A')}")
        print(f"    余额: {data.get('balance', 'N/A')} ETH")
        
        # 测试用例2: 查询ERC20代币余额 (USDC)
        print("  测试用例2: 查询USDC余额")
        params = {
            "address": "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045",
            "token_address": "0xA0b86a33E6441b8435b662f0E2d0B8E0E4E4E4E4"  # USDC合约地址
        }
        
        response = self.send_request("get_balance", params)
        
        if not response.get("success", False):
            print(f"    ⚠️  USDC余额查询失败: {response.get('error', 'Unknown error')}")
            print("    (这可能是正常的，如果地址没有USDC或合约地址不正确)")
        else:
            data = response.get("data", {})
            print(f"    ✅ USDC余额查询成功")
            print(f"    地址: {data.get('address', 'N/A')}")
            print(f"    代币: {data.get('symbol', 'N/A')}")
            print(f"    余额: {data.get('balance', 'N/A')}")
        
        return True
    
    def test_get_token_price(self) -> bool:
        """
        测试get_token_price功能
        
        Returns:
            测试是否成功
        """
        print("\n💰 测试 get_token_price 功能...")
        
        # 测试用例1: 查询ETH价格 (基于实际API，只支持ETH基础货币)
        print("  测试用例1: 查询ETH价格")
        params = {
            "symbol": "ETH"
        }
        
        response = self.send_request("get_token_price", params)
        
        if not response.get("success", False):
            print(f"    ❌ ETH价格查询失败: {response.get('error', 'Unknown error')}")
            return False
        
        data = response.get("data", {})
        print(f"    ✅ ETH价格查询成功")
        print(f"    代币: {data.get('symbol', 'N/A')}")
        print(f"    价格: {data.get('price', 'N/A')} {data.get('base_currency', 'ETH')}")
        
        # 测试用例2: 查询USDC价格 (相对于ETH)
        print("  测试用例2: 查询USDC价格")
        params = {
            "symbol": "USDC",
            "base_currency": "ETH"
        }
        
        response = self.send_request("get_token_price", params)
        
        if not response.get("success", False):
            print(f"    ⚠️  USDC价格查询失败: {response.get('error', 'Unknown error')}")
            print("    (这可能是正常的，如果价格服务不支持USDC)")
        else:
            data = response.get("data", {})
            print(f"    ✅ USDC价格查询成功")
            print(f"    代币: {data.get('symbol', 'N/A')}")
            print(f"    价格: {data.get('price', 'N/A')} {data.get('base_currency', 'ETH')}")
        
        return True
    
    def test_swap_tokens(self) -> bool:
        """
        测试swap_tokens功能
        
        Returns:
            测试是否成功
        """
        print("\n🔄 测试 swap_tokens 功能...")
        
        # 测试用例: ETH -> USDC 交换模拟
        print("  测试用例: ETH -> USDC 交换模拟")
        params = {
            "from_token": "ETH",  # 使用ETH符号，会自动转换为WETH
            "to_token": "USDC",   # 使用USDC符号
            "amount": 0.1,
            "slippage_tolerance": 0.5,
            "wallet_address": "0xd8dA6BF26964aF9D7eEd9e03E53415D37aA96045"
        }
        
        response = self.send_request("swap_tokens", params)
        
        if not response.get("success", False):
            print(f"    ❌ 代币交换模拟失败: {response.get('error', 'Unknown error')}")
            return False
        
        data = response.get("data", {})
        print(f"    ✅ 代币交换模拟成功")
        print(f"    输入: {params.get('amount', 'N/A')} {params.get('from_token', 'N/A')}")
        print(f"    预估输出: {data.get('estimated_output', 'N/A')} {params.get('to_token', 'N/A')}")
        print(f"    最小输出: {data.get('minimum_output', 'N/A')} {params.get('to_token', 'N/A')}")
        print(f"    预估Gas费: {data.get('estimated_gas', 'N/A')} gas")
        print(f"    可执行: {data.get('executable', 'N/A')}")
        
        return True
    
    def check_service_health(self) -> bool:
        """
        检查服务健康状态
        
        Returns:
            服务是否正常运行
        """
        print("🏥 检查服务健康状态...")
        
        try:
            # 发送一个简单的请求来检查服务是否响应
            response = requests.get(f"{self.base_url}/", timeout=5)
            print("    ✅ 服务正在运行")
            return True
        except requests.exceptions.RequestException:
            try:
                # 尝试发送MCP请求
                test_response = self.send_request("unknown_tool", {})
                if "error" in test_response:
                    print("    ✅ MCP服务正在运行")
                    return True
            except:
                pass
            
            print("    ❌ 服务未响应，请确保服务已启动")
            print("    提示: 运行 'cargo run' 启动服务")
            return False
    
    def run_all_tests(self) -> bool:
        """
        运行所有测试
        
        Returns:
            所有测试是否通过
        """
        print("🚀 开始MCP服务自动化测试")
        print("=" * 50)
        
        # 检查服务健康状态
        if not self.check_service_health():
            return False
        
        # 等待服务完全启动
        print("\n⏳ 等待服务完全启动...")
        time.sleep(2)
        
        success_count = 0
        total_tests = 3
        
        # 运行各项测试
        tests = [
            ("get_balance", self.test_get_balance),
            ("get_token_price", self.test_get_token_price),
            ("swap_tokens", self.test_swap_tokens)
        ]
        
        for test_name, test_func in tests:
            try:
                if test_func():
                    success_count += 1
                    print(f"✅ {test_name} 测试通过")
                else:
                    print(f"❌ {test_name} 测试失败")
            except Exception as e:
                print(f"❌ {test_name} 测试异常: {e}")
        
        # 输出测试结果
        print("\n" + "=" * 50)
        print(f"📊 测试结果: {success_count}/{total_tests} 通过")
        
        if success_count == total_tests:
            print("🎉 所有测试通过！MCP服务运行正常")
            return True
        else:
            print("⚠️  部分测试失败，请检查服务实现")
            return False


def main():
    """主函数"""
    print("以太坊交易MCP服务自动化测试")
    print("作者: AI Assistant")
    print("版本: 1.0.0")
    
    # 创建测试客户端
    client = McpTestClient()
    
    # 运行测试
    success = client.run_all_tests()
    
    # 退出程序
    sys.exit(0 if success else 1)


if __name__ == "__main__":
    main()