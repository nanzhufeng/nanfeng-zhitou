import {useState,type ReactNode} from 'react';
import {isTauri} from '@tauri-apps/api/core';
import {openUrl} from '@tauri-apps/plugin-opener';
import {localBuildTime,readBuildInformation,type BuildInfo} from './buildInformation';
import {WorkspacePageHeading} from './WorkspacePageHeading';
import {WorkspaceContentHeading} from './WorkspaceContentHeading';
import {WorkspaceRecordFields} from './WorkspaceRecordFields';
import './about-confirmed.css';

const projectUrl = 'https://github.com/nanzhufeng/nanfeng-zhitou';

export function AboutPanel({buildInfo,onBack,backLabel='返回设置'}: {
  buildInfo?: BuildInfo | null;
  onBack: () => void;
  backLabel?: string;
}) {
  const [linkError,setLinkError] = useState(false);
  const build = readBuildInformation(buildInfo);
  const versionRows: [string, ReactNode][] = [
    ['平台', build.platform ?? '不可用'],
    ['版本', build.version ?? '不可用'],
  ];
  if (build.platform === 'Android') versionRows.push(['构建号', build.androidBuild ?? '不可用']);
  versionRows.push(
    ['构建时间', build.date
      ? <time dateTime={build.date.toISOString()}>{localBuildTime(build.date)}</time> : '未嵌入'],
    ['构建基准 Commit', build.commit ? <code title={build.commit}>{build.commit}</code> : '未嵌入'],
  );
  if (build.sourceState) versionRows.push(['源码状态', build.sourceState]);

  return <section className="workspace-about secondary-workspace-page" aria-label="关于南枫智投">
    <WorkspacePageHeading title="关于" onBack={onBack} backLabel={backLabel}/>
    <div className="secondary-workspace-content">
      <div className="workspace-about-card">
        <section>
          <WorkspaceContentHeading title="产品信息"/>
          <p><strong>南枫智投</strong></p>
          <p>本地优先的个人投资决策工作区。</p>
        </section>
        <section>
          <WorkspaceContentHeading title="版本信息"/>
          <WorkspaceRecordFields rows={versionRows}/>
        </section>
        <section>
          <WorkspaceContentHeading title="开发者信息"/>
          <WorkspaceRecordFields rows={[
            ['开发者','席瑞'],
            ['联系邮箱','nanzhufeng.studio@gmail.com'],
            ['源码与更新',<><a href={projectUrl} target="_blank" rel="noopener noreferrer" onClick={event=>{
              if (!isTauri()) return;
              event.preventDefault();
              setLinkError(false);
              void openUrl(projectUrl).catch(()=>setLinkError(true));
            }}>GitHub · nanzhufeng/nanfeng-zhitou</a> <span className="about-repository-access">需仓库访问权限</span></>],
            ['版权所有','© 2026 席瑞'],
          ]}/>
          {linkError&&<p role="alert">无法打开 GitHub，请检查系统浏览器后重试。</p>}
        </section>
      </div>
    </div>
  </section>;
}
